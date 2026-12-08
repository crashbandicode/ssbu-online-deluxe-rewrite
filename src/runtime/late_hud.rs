//! TrainingRooms' late HUD table (`crate::late_hud`). The diagnostics thread
//! looks the export up once a second until it is found, checks it and copies
//! its entries; hooks read atomics only, and every TrainingRooms entry returns
//! without waiting. Without TrainingRooms, or with another table version, the
//! render sequence draws and closes the Training pass at the game's own sites.
use crate::late_hud::{self as m, LateHudV1};
use std::sync::atomic::{AtomicU64, AtomicU8, AtomicUsize, Ordering};

/// 0 not looked up yet or absent, 1 found, 2 refused for the boot.
static TABLE: AtomicU8 = AtomicU8::new(0);
static BEGIN: AtomicUsize = AtomicUsize::new(0);
static LATE: AtomicUsize = AtomicUsize::new(0);
static CANCEL: AtomicUsize = AtomicUsize::new(0);
/// The frame whose Training pass Draw the Draw job held, plus one; 0 for none.
static HELD: AtomicU64 = AtomicU64::new(0);
/// The held pass's close arguments (main thread only): frame plus one,
/// manager, the four wrapper words, the flag.
static PASS_FRAME: AtomicU64 = AtomicU64::new(0);
static PASS_MANAGER: AtomicUsize = AtomicUsize::new(0);
static PASS_WRAPPER: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
static PASS_FLAG: AtomicU64 = AtomicU64::new(0);
/// `renderer-status.txt`: frames held, redrawn and recalculated late, drawn at
/// the close site, cancelled after a skipped relocation, and redrawn holders
/// left as the walk drew them because they were not on the Training list.
static COUNTS: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

type Get = unsafe extern "C" fn() -> *const LateHudV1;
type Begin = unsafe extern "C" fn(u64) -> u32;
type Late = unsafe extern "C" fn(u64) -> usize;
type Cancel = unsafe extern "C" fn(u64);

/// Diagnostics thread, every iteration (half a second).
pub(super) fn poll(iteration: u64) {
    if TABLE.load(Ordering::Relaxed) != 0 || !iteration.is_multiple_of(2) {
        return;
    }
    let mut address = 0usize;
    // SAFETY: a NUL-terminated name and a local out slot.
    let result = unsafe { skyline::nn::ro::LookupSymbol(&mut address, m::SYMBOL.as_ptr()) };
    if result != 0 || address == 0 {
        return;
    }
    // SAFETY: each address is checked mapped before it is read or called.
    match unsafe { table(address) } {
        Some([begin, late, cancel]) => {
            BEGIN.store(begin, Ordering::Relaxed);
            LATE.store(late, Ordering::Relaxed);
            CANCEL.store(cancel, Ordering::Relaxed);
            TABLE.store(1, Ordering::Release);
        }
        None => TABLE.store(2, Ordering::Relaxed),
    }
}

unsafe fn table(get: usize) -> Option<[usize; 3]> {
    let callable = |at: usize| at & 3 == 0 && super::memory::executable(at, 4);
    if !callable(get) {
        return None;
    }
    let get: Get = std::mem::transmute(get);
    let table = get();
    let at = table as usize;
    if at == 0
        || !at.is_multiple_of(core::mem::align_of::<LateHudV1>())
        || !super::memory::accessible(at, core::mem::size_of::<LateHudV1>(), false)
    {
        return None;
    }
    let words = core::ptr::read_volatile(table.cast::<[u32; 2]>());
    if !m::accepts(words[0], words[1]) {
        return None;
    }
    let entries = core::ptr::read_volatile(table.cast::<u8>().add(8).cast::<[usize; 3]>());
    entries.iter().all(|&entry| callable(entry)).then_some(entries)
}

fn entry(slot: &AtomicUsize) -> Option<usize> {
    (TABLE.load(Ordering::Acquire) == 1).then(|| slot.load(Ordering::Relaxed))
}

/// The Draw job, at the Training pass's Draw: true when `frame` relocates
/// (`active`) and TrainingRooms took it, so the Draw is held. Every frame
/// replaces the hold.
pub(super) unsafe fn begin(frame: u64, active: impl FnOnce() -> bool) -> bool {
    let Some(begin) = entry(&BEGIN) else {
        return false;
    };
    let taken = active() && {
        let begin: Begin = std::mem::transmute(begin);
        begin(frame) == 1
    };
    HELD.store(if taken { frame + 1 } else { 0 }, Ordering::Release);
    taken
}

/// The close site takes the Draw job's hold (`crate::late_hud::close`).
pub(super) fn take_held() -> u64 {
    HELD.swap(0, Ordering::Acquire)
}

/// Keep the Training pass's close arguments for after the fighter work.
pub(super) unsafe fn hold(frame: u64, manager: *mut u8, wrapper: *const u64, flag: u32) {
    for (k, slot) in PASS_WRAPPER.iter().enumerate() {
        slot.store(*wrapper.add(k), Ordering::Relaxed);
    }
    PASS_MANAGER.store(manager as usize, Ordering::Relaxed);
    PASS_FLAG.store(u64::from(flag), Ordering::Relaxed);
    PASS_FRAME.store(frame + 1, Ordering::Relaxed);
    COUNTS[0].fetch_add(1, Ordering::Relaxed);
}

/// The held pass: its frame, manager, wrapper and flag.
pub(super) struct Held {
    pub frame: u64,
    pub manager: *mut u8,
    pub wrapper: [u64; 4],
    pub flag: u32,
}

/// The held pass, once.
pub(super) fn take_pass() -> Option<Held> {
    let frame = PASS_FRAME.swap(0, Ordering::Relaxed).checked_sub(1)?;
    Some(Held {
        frame,
        manager: PASS_MANAGER.load(Ordering::Relaxed) as *mut u8,
        wrapper: PASS_WRAPPER.each_ref().map(|word| word.load(Ordering::Relaxed)),
        flag: PASS_FLAG.load(Ordering::Relaxed) as u32,
    })
}

/// TrainingRooms' redraw of a held frame: the holder it redrew, if any.
pub(super) unsafe fn late(frame: u64) -> Option<usize> {
    let late: Late = std::mem::transmute(entry(&LATE)?);
    Some(late(frame)).filter(|&holder| holder != 0)
}

/// A redrawn holder was recalculated, or refused.
pub(super) fn note_recalculated(done: bool) {
    COUNTS[if done { 1 } else { 4 }].fetch_add(1, Ordering::Relaxed);
}

/// A begun frame drawn without the redraw: at the close site (`here`) or after
/// a skipped relocation.
pub(super) unsafe fn cancel(frame: u64, here: bool) {
    COUNTS[if here { 2 } else { 3 }].fetch_add(1, Ordering::Relaxed);
    let Some(cancel) = entry(&CANCEL) else {
        return;
    };
    let cancel: Cancel = std::mem::transmute(cancel);
    cancel(frame);
}

/// `renderer-status.txt`'s lines.
pub(super) fn status() -> String {
    let state = match TABLE.load(Ordering::Acquire) {
        1 => "found",
        2 => "refused",
        _ => "absent",
    };
    let hooks = if super::render_sequence::TRAINING_HOOKS.load(Ordering::Acquire) {
        "installed"
    } else {
        "declined"
    };
    let [held, late, here, cancelled, refused] =
        COUNTS.each_ref().map(|count| count.load(Ordering::Relaxed));
    format!(
        "late_hud={state}\nlate_hud_hooks={hooks}\nlate_hud_held={held}\n\
         late_hud_redrawn={late}\nlate_hud_drawn_at_close={here}\n\
         late_hud_cancelled={cancelled}\nlate_hud_unlisted={refused}"
    )
}
