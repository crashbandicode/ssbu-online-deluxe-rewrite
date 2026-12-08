//! Fighter rendering is recorded after scene updates, using a per-frame decision.
//! Persistent hooks follow the modern host's ordering; no runtime text rewrites.
use super::{logging, memory, record, Code};
use skyline::hooks::{getRegionAddress, InlineCtx, Region};
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, AtomicUsize, Ordering};

const RECORD_FIGHTERS: usize = 0x374bb04;
const DISPATCH: usize = 0x374c600;
const POST_SCENE: usize = 0x374cd64;
const MODELS: usize = 0x3ab590;
const INIT_WORKER: usize = 0x3549720;
const WAIT_WORKER: usize = 0x354ccd0;
const SUBMIT_WORKER: usize = 0x35487f0;
const FIGHTER_WORKER: usize = 0x374f600;
const MANAGER: usize = 0x5333120;
const QUEUE: usize = 0x5333558;
const TLS: usize = 0x5333f58;
/// The Draw job's Draw of the Training pass (render kind 1), on the game's second worker.
const TRAINING_DRAW: usize = 0x374d8e4;
/// The main thread's close of the Training pass.
const TRAINING_CLOSE: usize = 0x374c418;
const DRAW_KIND: usize = 0x3785bf0;
const CLOSE_KIND: usize = 0x3785da0;
const TRAINING_KIND: u32 = 1;
/// The manager's per-kind holder lists, `[begin, end)` at `+0x18 + kind * 0x18`
/// (`CLOSE_KIND`'s `madd` and `ldp`): the offset and the stride are both 0x18.
const KIND_LISTS: usize = 0x18;
/// The UI walk's recalculation of one holder (`main+0x375efa4..0x375efd0`):
/// its DrawInfo at `+0x50`, layout at `+0x458`, Calculate in vtable slot
/// `0x98`, and the buffer map, unmap and finish around it.
const HOLDER_DRAW_INFO: usize = 0x50;
const HOLDER_LAYOUT: usize = 0x458;
const CALCULATE_SLOT: usize = 0x98;
const MAP_BUFFER: usize = 0x44cb0;
const UNMAP_BUFFER: usize = 0x44d00;
const FINISH_BUFFER: usize = 0x44d40;

static FRAME_ACTIVE: AtomicBool = AtomicBool::new(false);
static MODEL_ORIGINAL: AtomicUsize = AtomicUsize::new(0);
pub(super) static FRAMES: AtomicU64 = AtomicU64::new(0);
pub(super) static MODELS_MOVED: AtomicU64 = AtomicU64::new(0);
pub(super) static DISPATCHES: AtomicU64 = AtomicU64::new(0);
/// Every post-scene pass, active or not: the clock for the teardown guard.
static SCENE_FRAMES: AtomicU64 = AtomicU64::new(0);
/// Bumped on every `nn::ro::UnloadModule` entry (see `fighter_probe`).
static UNLOAD_EPOCH: AtomicU64 = AtomicU64::new(0);
/// The unload epoch this frame's fighter recording saw.
static FRAME_UNLOAD_EPOCH: AtomicU64 = AtomicU64::new(0);
/// Scene frame from which render opts may relocate again after an unload.
static QUIET_UNTIL_FRAME: AtomicU64 = AtomicU64::new(0);
/// Post-scene passes that skipped the relocated work (`renderer-status.txt`).
pub(super) static GUARD_SKIPS: AtomicU64 = AtomicU64::new(0);
/// The Training pass hooks for TrainingRooms' late HUD step passed their signatures and installed.
pub(super) static TRAINING_HOOKS: AtomicBool = AtomicBool::new(false);

/// Called from the module-unload hook for every module. See
/// `crate::teardown_guard` for why the relocation must not run on a frame
/// whose scene update unloaded modules.
pub(super) fn note_module_unload() {
    UNLOAD_EPOCH.fetch_add(1, Ordering::AcqRel);
}

unsafe fn base() -> usize {
    getRegionAddress(Region::Text) as usize
}
type ModelFn = unsafe extern "C" fn(*mut u8);
type InitFn = unsafe extern "C" fn(*mut u8, *const (), u32, i32);
type WaitFn = unsafe extern "C" fn(u32, *mut u32);
type DrawFn = unsafe extern "C" fn(*mut u8, u32);
type CloseFn = unsafe extern "C" fn(*mut u8, u32, *const u64, u32);
type BufferFn = unsafe extern "C" fn(*mut u8, u32);
type UnmapFn = unsafe extern "C" fn(*mut u8);
type CalculateFn = unsafe extern "C" fn(*mut u8, *mut u8, u32);

unsafe fn draw_kind(manager: *mut u8, kind: u32) {
    let f: DrawFn = std::mem::transmute(base() + DRAW_KIND);
    f(manager, kind);
}

unsafe fn close_kind(manager: *mut u8, kind: u32, wrapper: *const u64, flag: u32) {
    let f: CloseFn = std::mem::transmute(base() + CLOSE_KIND);
    f(manager, kind, wrapper, flag);
}

unsafe fn initialize(record: *mut u8, function: *const (), a: u32, b: i32) {
    let f: InitFn = std::mem::transmute(base() + INIT_WORKER);
    f(record, function, a, b);
}

unsafe extern "C" fn model_hook(manager: *mut u8) {
    if !FRAME_ACTIVE.load(Ordering::Acquire) {
        update_models(manager);
    }
}
unsafe fn update_models(manager: *mut u8) {
    let address = MODEL_ORIGINAL.load(Ordering::Acquire);
    assert_ne!(address, 0, "model update trampoline unavailable");
    let original: ModelFn = std::mem::transmute(address);
    original(manager);
}

/// Whether this frame relocates the fighter work. Inside the quiet window after
/// a module unload the game keeps its own ordering for the whole frame (model
/// update and recording at their original sites, no deferred dispatch).
fn relocation_active() -> bool {
    let decision = crate::render_policy::load_decision();
    let quiet = !crate::teardown_guard::relocation_allowed(
        SCENE_FRAMES.load(Ordering::Relaxed),
        QUIET_UNTIL_FRAME.load(Ordering::Acquire),
    );
    !quiet
        && if decision.live {
            decision.render_opts
        } else {
            super::renderer::mode().render_opts()
        }
}

#[skyline::hook(offset = RECORD_FIGHTERS, inline)]
unsafe fn deluxe_rewrite_record_fighters(ctx: &InlineCtx) {
    // One present-thread snapshot. Later dispatch and post-scene hooks read the latch.
    let active = relocation_active();
    FRAME_UNLOAD_EPOCH.store(UNLOAD_EPOCH.load(Ordering::Acquire), Ordering::Release);
    super::api_trace::mark_thread(crate::capture::KIND_RECORD_FIGHTERS, i32::from(active));
    FRAME_ACTIVE.store(active, Ordering::Release);
    if !active {
        // Replaces precisely the original BL; the four ABI arguments survive.
        initialize(
            ctx.registers[0].x() as *mut u8,
            ctx.registers[1].x() as *const (),
            ctx.registers[2].w(),
            ctx.registers[3].w() as i32,
        );
    }
}

/// The Draw job runs before the latch, so it asks the latch's own question for
/// this frame. TrainingRooms takes the frame (`crate::late_hud`) or the game's
/// Draw runs here; replaces precisely the original BL.
#[skyline::hook(offset = TRAINING_DRAW, inline)]
unsafe fn deluxe_rewrite_training_draw(ctx: &InlineCtx) {
    if !super::late_hud::begin(SCENE_FRAMES.load(Ordering::Relaxed), relocation_active) {
        draw_kind(ctx.registers[0].x() as *mut u8, ctx.registers[1].w());
    }
}

/// The Draw job has joined. A taken frame that relocates keeps its Draw and
/// close for after the fighter work; otherwise the pass is drawn here when it
/// was not, then closed. Replaces precisely the original BL.
#[skyline::hook(offset = TRAINING_CLOSE, inline)]
unsafe fn deluxe_rewrite_training_close(ctx: &InlineCtx) {
    use crate::late_hud::Close;
    let manager = ctx.registers[0].x() as *mut u8;
    let kind = ctx.registers[1].w();
    let wrapper = ctx.registers[2].x() as *const u64;
    let flag = ctx.registers[3].w();
    let frame = SCENE_FRAMES.load(Ordering::Relaxed);
    match crate::late_hud::close(
        super::late_hud::take_held(),
        frame,
        FRAME_ACTIVE.load(Ordering::Acquire),
    ) {
        Close::Here => close_kind(manager, kind, wrapper, flag),
        Close::Hold => super::late_hud::hold(frame, manager, wrapper, flag),
        Close::DrawHere { cancel } => {
            super::late_hud::cancel(cancel, true);
            draw_kind(manager, kind);
            close_kind(manager, kind, wrapper, flag);
        }
    }
}

/// The UI walk's own sequence for one holder (`main+0x375efa4..0x375efd0`)
/// without its buffer-slot select: map the buffer the walk filled this frame,
/// Calculate the layout, unmap, finish. Only for a holder on `manager`'s
/// Training draw list whose Draw is still held.
unsafe fn recalculate(manager: *mut u8, holder: usize) -> bool {
    let list = manager
        .add(KIND_LISTS + TRAINING_KIND as usize * KIND_LISTS)
        .cast::<*const usize>();
    let (begin, end) = (*list, *list.add(1));
    let holders = if begin.is_null() || end < begin {
        &[][..]
    } else {
        std::slice::from_raw_parts(begin, end.offset_from(begin) as usize)
    };
    if !crate::late_hud::listed(holders, holder) {
        return false;
    }
    let layout = *((holder + HOLDER_LAYOUT) as *const *mut u8);
    if layout.is_null() {
        return false;
    }
    let info = (holder + HOLDER_DRAW_INFO) as *mut u8;
    let map: BufferFn = std::mem::transmute(base() + MAP_BUFFER);
    let unmap: UnmapFn = std::mem::transmute(base() + UNMAP_BUFFER);
    let finish: BufferFn = std::mem::transmute(base() + FINISH_BUFFER);
    let vtable = *layout.cast::<*const usize>();
    let calculate: CalculateFn = std::mem::transmute(*vtable.add(CALCULATE_SLOT / 8));
    map(info, 0);
    calculate(layout, info, 0);
    unmap(info);
    finish(info, 0);
    true
}

/// The held Training pass, on every post-scene path: redrawn by TrainingRooms
/// when this frame ran the fighter work (`late`) and its holder recalculated,
/// then drawn and closed before the queue is submitted.
unsafe fn finish_training(late: Option<u64>) {
    use crate::late_hud::Finish;
    let Some(pass) = super::late_hud::take_pass() else {
        return;
    };
    match crate::late_hud::finish(pass.frame, late) {
        Finish::Late(frame) => {
            if let Some(holder) = super::late_hud::late(frame) {
                super::late_hud::note_recalculated(recalculate(pass.manager, holder));
            }
        }
        Finish::Cancel(frame) => super::late_hud::cancel(frame, false),
    }
    draw_kind(pass.manager, TRAINING_KIND);
    close_kind(pass.manager, TRAINING_KIND, pass.wrapper.as_ptr(), pass.flag);
}

#[skyline::hook(offset = DISPATCH, inline)]
unsafe fn deluxe_rewrite_defer_dispatch(ctx: &mut InlineCtx) {
    if FRAME_ACTIVE.load(Ordering::Acquire) {
        // The displaced CMP and following BEQ remain intact.
        ctx.registers[8].set_x(1);
    }
}

unsafe fn submit_queue() {
    let queue = (base() + QUEUE) as *mut u8;
    // The original game reads +0x20. The archive's *mut ().add(0x20)
    // accidentally read +0 because () has zero size. Use the game semantics.
    if *queue.add(0x20) == 1 {
        return;
    }
    let busy = &*queue.add(8).cast::<AtomicU8>();
    // Match the original LDAXRB/STXRB exchange loop: bit0 is the lock.
    // A plain store (as in the archive) would bypass its mutual exclusion.
    while busy.swap(1, Ordering::Acquire) & 1 != 0 {
        std::hint::spin_loop();
    }
    let mut link = queue.cast::<*mut u8>();
    let mut node = *link;
    while !node.is_null() {
        let next = *node.add(0x48).cast::<*mut u8>();
        match *node.add(0x70) {
            2 => {
                *link = next;
                let vtable = *node.cast::<*const usize>();
                let destroy: unsafe extern "C" fn(*mut u8) = std::mem::transmute(*vtable.add(1));
                destroy(node);
                node = next;
                continue;
            }
            1 => {}
            _ => initialize(
                node.add(8),
                (base() + SUBMIT_WORKER) as *const (),
                *node.add(0x68).cast::<u32>(),
                *node.add(0x6c).cast::<i32>(),
            ),
        }
        link = node.add(0x48).cast();
        node = next;
    }
    busy.store(0, Ordering::Release);
    DISPATCHES.fetch_add(1, Ordering::Relaxed);
}

#[skyline::hook(offset = POST_SCENE, inline)]
unsafe fn deluxe_rewrite_post_scene(_: &InlineCtx) {
    let active = FRAME_ACTIVE.load(Ordering::Acquire);
    super::api_trace::mark_thread(crate::capture::KIND_POST_SCENE, i32::from(active));
    let scene_frame = SCENE_FRAMES.fetch_add(1, Ordering::Relaxed);
    if !active {
        finish_training(None);
        return;
    }
    // A module unloaded during this frame's scene update: the fighters the
    // relocated model update would touch are being torn down. Skip the
    // relocated work, still dispatch the queue the deferred hook held back,
    // and run the game's own ordering for the next quiet window.
    let epoch = UNLOAD_EPOCH.load(Ordering::Acquire);
    if crate::teardown_guard::teardown_detected(FRAME_UNLOAD_EPOCH.load(Ordering::Acquire), epoch) {
        QUIET_UNTIL_FRAME.store(
            crate::teardown_guard::quiet_until(scene_frame),
            Ordering::Release,
        );
        GUARD_SKIPS.fetch_add(1, Ordering::Relaxed);
        record(Code::RenderTeardownGuard, epoch, scene_frame);
        finish_training(None);
        submit_queue();
        FRAMES.fetch_add(1, Ordering::Relaxed);
        return;
    }
    let manager = *((base() + MANAGER) as *const *mut u8);
    if !manager.is_null() {
        update_models(manager);
        MODELS_MOVED.fetch_add(1, Ordering::Relaxed);
    }
    // The game's worker record is 64 bytes. It must outlive its awaited task.
    let mut worker = [0u32; 16];
    initialize(
        worker.as_mut_ptr().cast(),
        (base() + FIGHTER_WORKER) as *const (),
        0,
        0,
    );
    if worker[4] != 0 {
        let slots = (base() + TLS) as *const *const u8;
        let slot = *slots.add(worker[5] as usize);
        let wait: WaitFn = std::mem::transmute(base() + WAIT_WORKER);
        wait(*slot.add(0x10).cast::<u32>(), worker.as_mut_ptr().add(4));
    }
    finish_training(Some(scene_frame));
    // No dynamic-resolution subsystem is installed. Preserve the game's
    // original resolution updates rather than adding the host's DRS callback.
    submit_queue();
    FRAMES.fetch_add(1, Ordering::Relaxed);
}

pub(super) fn preflight() -> bool {
    let signatures = [
        (RECORD_FIGHTERS, 0x97f7f707),
        (0x374baf0, 0x90000021), // original fighter function address
        (0x374baf4, 0x91180021),
        (DISPATCH, 0x7100051f),
        (DISPATCH + 4, 0x54000520),
        (POST_SCENE, 0xb000df68),
        (MODELS, 0xd10343ff),
        (MODELS + 4, 0xa9076ffc),
        (MODELS + 8, 0xa90867fa),
        (MODELS + 12, 0xa9095ff8),
        (MODELS + 16, 0xa90a57f6),
        (INIT_WORKER, 0xa9bb67fa),
        (WAIT_WORKER, 0xd10183ff),
        (SUBMIT_WORKER, 0xa9bd57f6),
    ];
    unsafe {
        signatures
            .iter()
            .all(|&(offset, word)| super::renderer::expect(offset, word))
            && [MANAGER, QUEUE, TLS]
                .iter()
                .all(|offset| memory::accessible(base() + offset, 0x28, false))
    }
}

/// The Training pass sites, the two functions their BLs call, the kind list
/// `CLOSE_KIND` reads and the walk's holder recalculation. A mismatch leaves
/// the pass at the game's own sites.
fn training_preflight() -> bool {
    let signatures = [
        (TRAINING_DRAW - 4, 0x320003e1), // orr w1, wzr, #1
        (TRAINING_DRAW, 0x9400e0c3),     // bl DRAW_KIND
        (TRAINING_CLOSE - 0x14, 0x320003e1),
        (TRAINING_CLOSE, 0x9400e662), // bl CLOSE_KIND
        (DRAW_KIND, 0xf81a0ffb),
        (DRAW_KIND + 4, 0xa90167fa),
        (CLOSE_KIND, 0xd10183ff),
        (CLOSE_KIND + 4, 0xa90357f6),
        (0x3785dc4, 0x9b090109), // madd x9, x8, x9 (0x18), x0
        (0x3785dc8, 0xa941a52a), // ldp x10, x9, [x9, #0x18]
        (0x375ef00, 0xf9422ee0), // ldr x0, [x23, #0x458]
        (0x375ef90, 0x910142f3), // add x19, x23, #0x50
        (0x375efa4, 0x97239743), // bl MAP_BUFFER
        (0x375efb0, 0xf9404d08), // ldr x8, [x8, #0x98]
        (0x375efc4, 0x9723974f), // bl UNMAP_BUFFER
        (0x375efd0, 0x9723975c), // bl FINISH_BUFFER
        (MAP_BUFFER, 0xa9be4ff4),
        (MAP_BUFFER + 4, 0xa9017bfd),
        (UNMAP_BUFFER, 0xf81e0ff3),
        (UNMAP_BUFFER + 4, 0xa9017bfd),
        (FINISH_BUFFER, 0xf9406408),
        (FINISH_BUFFER + 4, 0xb4000048),
    ];
    unsafe {
        signatures
            .iter()
            .all(|&(offset, word)| super::renderer::expect(offset, word))
    }
}

unsafe fn install_training() {
    if !training_preflight() {
        return;
    }
    if skyline::patching::Patch::in_text(TRAINING_DRAW).nop().is_err() {
        return;
    }
    if skyline::patching::Patch::in_text(TRAINING_CLOSE).nop().is_err() {
        skyline::patching::Patch::in_text(TRAINING_DRAW)
            .data(0x9400e0c3u32)
            .expect("Training pass patch rollback failed");
        return;
    }
    skyline::install_hooks!(deluxe_rewrite_training_draw, deluxe_rewrite_training_close);
    for offset in [TRAINING_DRAW, TRAINING_CLOSE] {
        let word = *((base() + offset) as *const u32);
        super::record_install(Code::HookInstalled, offset as u64, word as u64);
        assert!(
            word & 0xfc00_0000 == 0x1400_0000 || word == 0x5800_0051,
            "sequence hook did not install at {offset:x}"
        );
    }
    TRAINING_HOOKS.store(true, Ordering::Release);
}

/// Called only after every family signature passes, while mode is still Vanilla.
pub(super) unsafe fn install() {
    logging::startup_phase("renderer_sequence_install");
    skyline::patching::Patch::in_text(RECORD_FIGHTERS)
        .nop()
        .expect("fighter recording patch failed");
    let mut original: *mut c_void = std::ptr::null_mut();
    skyline::hooks::A64HookFunction(
        (base() + MODELS) as *const c_void,
        model_hook as *const c_void,
        &mut original,
    );
    assert!(
        !original.is_null(),
        "model update hook returned no trampoline"
    );
    MODEL_ORIGINAL.store(original as usize, Ordering::Release);
    skyline::install_hooks!(
        deluxe_rewrite_record_fighters,
        deluxe_rewrite_defer_dispatch,
        deluxe_rewrite_post_scene
    );
    for offset in [MODELS, RECORD_FIGHTERS, DISPATCH, POST_SCENE] {
        let word = *((base() + offset) as *const u32);
        super::record_install(Code::HookInstalled, offset as u64, word as u64);
        assert!(
            word & 0xfc00_0000 == 0x1400_0000 || word == 0x5800_0051,
            "sequence hook did not install at {offset:x}"
        );
    }
    install_training();
    logging::startup_phase("renderer_sequence_ready");
}
