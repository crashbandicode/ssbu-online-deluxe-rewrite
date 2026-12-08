//! Read-only record of one `common` module load, plus the host-side Main guard.
//!
//! The Switch observer copies bytes into this struct. This module does not
//! install a hook. `call_line_status` at export `0x9ea0` is an identity check
//! only: its fourth word moves `x8` into `x20`, so it is not the logical Main.
//! Smashline's Main site is `common+0x3250`.

pub const WORD_COUNT: usize = 16;
/// `lua2cpp::L2CFighterBase::call_line_status` offset inside `common`.
pub const EXPORT_OFFSET: u64 = 0x9ea0;
/// Smashline logical Main site inside `common`. Not the export above.
pub const SITE_OFFSET: u64 = 0x3250;
/// skyline-smash bed642e `L2CAgent`: battle object, then module accessor.
pub const AGENT_BATTLE_OBJECT: usize = 0x38;
pub const AGENT_MODULE_ACCESSOR: usize = 0x40;
/// `BattleObject` id word. Category is the top nibble, matching
/// `utility::get_category` and `BATTLE_OBJECT_CATEGORY_FIGHTER`.
pub const OBJECT_ID: usize = 0x8;
pub const OBJECT_KIND: usize = 0xc;
/// `BattleObject::module_accessor`. Must equal `L2CAgent+0x40` before any SDK call.
pub const OBJECT_MODULE_ACCESSOR: usize = 0x20;
pub const FIGHTER_CATEGORY: u32 = 0;
/// First eight words observed at `common+0x3250` on the 13.0.5 probe.
pub const SITE_GUARD: [u32; 8] = [
    0xd101_43ff,
    0xf900_13f5,
    0xa903_4ff4,
    0xa904_7bfd,
    0x9101_03fd,
    0xaa00_03f3,
    0xaa01_03e0,
    0xaa01_03f4,
];
/// First eight words observed at the `call_line_status` export.
pub const EXPORT_GUARD: [u32; 8] = [
    0xa9be_4ff4,
    0xa901_7bfd,
    0x9100_43fd,
    0xaa08_03f4,
    0xd000_4008,
    0xf942_bd08,
    0xb940_0d08,
    0xaa00_03f3,
];
/// Export of `lua2cpp::L2CFighterBase::call_line_status`. Lookup only.
pub const CALL_LINE_SYMBOL: &[u8] = b"_ZN7lua2cpp14L2CFighterBase16call_line_statusEv\0";
/// `nn::ro::LoadModuleInternal(Module*, void const*, void*, size_t, int, bool)`.
pub const LOAD_MODULE_INTERNAL: &[u8] = b"_ZN2nn2ro18LoadModuleInternalEPNS0_6ModuleEPKvPvmib\0";
/// Installed nnsdk 0.6.0 binding. The probe hooks this symbol, not an internal.
pub const UNLOAD_MODULE: &[u8] = b"_ZN2nn2ro12UnloadModuleEPNS0_6ModuleE\0";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ObserveState {
    Idle,
    Observed,
    LookupMiss,
    Unmapped,
    Unloaded,
}

impl ObserveState {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Observed => "observed",
            Self::LookupMiss => "lookup_miss",
            Self::Unmapped => "unmapped",
            Self::Unloaded => "unloaded",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Observation {
    pub generation: u32,
    pub module: u64,
    pub base: u64,
    pub symbol: u64,
    pub offset: u64,
    pub symbol_words: [u32; WORD_COUNT],
    pub site_words: [u32; WORD_COUNT],
    pub lookup_ok: bool,
    pub symbol_readable: bool,
    pub site_readable: bool,
    pub offset_matches_cross_check: bool,
    pub state: ObserveState,
}

impl crate::hook_lock::Snapshot<32> for Observation {
    fn encode_snapshot(&self) -> [u64; 32] {
        let mut words = [0; 32];
        let [generation, module, base, symbol, offset, flags, pairs @ ..] = &mut words;
        *generation = self.generation.into();
        *module = self.module;
        *base = self.base;
        *symbol = self.symbol;
        *offset = self.offset;
        *flags = u64::from_le_bytes([
            self.state as u8,
            self.lookup_ok.into(),
            self.symbol_readable.into(),
            self.site_readable.into(),
            self.offset_matches_cross_check.into(),
            0,
            0,
            0,
        ]);
        const { assert!(6 + WORD_COUNT <= 32) };
        for (i, pair) in pairs[..WORD_COUNT].iter_mut().enumerate() {
            *pair = u64::from(self.symbol_words[i]) | u64::from(self.site_words[i]) << 32;
        }
        words
    }

    fn decode_snapshot(words: &[u64; 32]) -> Option<Self> {
        use crate::hook_lock::decode_flag;
        let [generation, module, base, symbol, offset, flags, pairs @ ..] = words;
        let [state, lookup, symbol_readable, site_readable, cross_check, ..] = flags.to_le_bytes();
        use ObserveState::*;
        const STATES: [ObserveState; 5] = [Idle, Observed, LookupMiss, Unmapped, Unloaded];
        Some(Self {
            generation: *generation as u32,
            module: *module,
            base: *base,
            symbol: *symbol,
            offset: *offset,
            state: *STATES.get(usize::from(state))?,
            lookup_ok: decode_flag(lookup.into())?,
            symbol_readable: decode_flag(symbol_readable.into())?,
            site_readable: decode_flag(site_readable.into())?,
            offset_matches_cross_check: decode_flag(cross_check.into())?,
            symbol_words: std::array::from_fn(|i| pairs[i] as u32),
            site_words: std::array::from_fn(|i| (pairs[i] >> 32) as u32),
        })
    }
}

impl Observation {
    pub const fn idle() -> Self {
        Self {
            generation: 0,
            module: 0,
            base: 0,
            symbol: 0,
            offset: 0,
            symbol_words: [0; WORD_COUNT],
            site_words: [0; WORD_COUNT],
            lookup_ok: false,
            symbol_readable: false,
            site_readable: false,
            offset_matches_cross_check: false,
            state: ObserveState::Idle,
        }
    }
}

pub struct LoadView<'a> {
    pub module: u64,
    pub result: u32,
    pub name: &'a [u8],
    pub base: Option<u64>,
    pub symbol: Option<u64>,
    pub symbol_words: Option<&'a [u32]>,
    pub site_words: Option<&'a [u32]>,
}

/// Exact `common` name. Seven bytes, NUL included. No UTF-8 conversion.
pub fn name_is_common(name: &[u8]) -> bool {
    name.len() >= 7 && name[..7] == *b"common\0"
}

pub fn note_load(current: Observation, view: LoadView<'_>) -> Observation {
    if view.result != 0 || !name_is_common(view.name) {
        return current;
    }
    let mut next = Observation {
        generation: current.generation.wrapping_add(1),
        module: view.module,
        ..Observation::idle()
    };
    let Some(base) = view.base.filter(|base| *base != 0) else {
        next.state = ObserveState::Unmapped;
        return next;
    };
    next.base = base;
    if let Some(symbol) = view.symbol.filter(|symbol| *symbol != 0) {
        next.symbol = symbol;
        next.lookup_ok = true;
        if symbol >= base {
            next.offset = symbol - base;
            next.offset_matches_cross_check = next.offset == EXPORT_OFFSET;
        }
    }
    if let Some(words) = exact_words(view.symbol_words) {
        next.symbol_words = words;
        next.symbol_readable = true;
    }
    if let Some(words) = exact_words(view.site_words) {
        next.site_words = words;
        next.site_readable = true;
    }
    next.state = if !next.lookup_ok {
        ObserveState::LookupMiss
    } else if !next.symbol_readable || !next.site_readable {
        ObserveState::Unmapped
    } else {
        ObserveState::Observed
    };
    next
}

pub fn note_unload(current: Observation, module: u64, result: u32) -> Observation {
    if result != 0 || module == 0 || module != current.module {
        return current;
    }
    Observation {
        generation: current.generation.wrapping_add(1),
        state: ObserveState::Unloaded,
        ..Observation::idle()
    }
}

/// Live Main-hook snapshot for the Performance row and `renderer-status.txt`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct HookView {
    pub callback_armed: bool,
    pub cut_in_installed: bool,
    pub count_only: bool,
}

impl HookView {
    pub const fn idle() -> Self {
        Self {
            callback_armed: false,
            cut_in_installed: false,
            count_only: false,
        }
    }
}

fn exact_words(words: Option<&[u32]>) -> Option<[u32; WORD_COUNT]> {
    let words = words?;
    if words.len() != WORD_COUNT {
        return None;
    }
    let mut out = [0; WORD_COUNT];
    out.copy_from_slice(words);
    Some(out)
}

pub const fn category_of(object_id: u32) -> u32 {
    object_id >> 28
}

pub const fn site_already_hooked(word: u32) -> bool {
    let opcode = word & 0xfc00_0000;
    opcode == 0x1400_0000 || opcode == 0x9400_0000 || word == 0x5800_0051
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ArmPlan {
    Install,
    Reject(&'static str),
}

pub fn arm_plan(export_offset: u64, export_head: &[u32], site_head: &[u32]) -> ArmPlan {
    if export_head.len() < 8 || site_head.len() < 8 {
        return ArmPlan::Reject("short");
    }
    if site_already_hooked(site_head[0]) {
        return ArmPlan::Reject("already_hooked");
    }
    if export_offset != EXPORT_OFFSET {
        return ArmPlan::Reject("export_offset");
    }
    if export_head[..8] != EXPORT_GUARD {
        return ArmPlan::Reject("export_words");
    }
    if site_head[..8] != SITE_GUARD {
        return ArmPlan::Reject("site_words");
    }
    ArmPlan::Install
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EntryTick {
    pub count: u32,
    pub kind: i32,
    pub first_status: i32,
    pub have_status: bool,
    pub slow: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TickLog {
    pub entries: [EntryTick; 8],
    pub rejects: u32,
    pub last_reject: u8,
    pub ticks: u32,
    pub present: u64,
    pub count_only: bool,
    pub main_armed: bool,
    pub cut_in_installed: bool,
    pub generation: u32,
}

impl TickLog {
    pub const fn idle() -> Self {
        Self {
            entries: [EntryTick {
                count: 0,
                kind: 0,
                first_status: 0,
                have_status: false,
                slow: 0,
            }; 8],
            rejects: 0,
            last_reject: 0,
            ticks: 0,
            present: 0,
            count_only: false,
            main_armed: false,
            cut_in_installed: false,
            generation: 0,
        }
    }

    pub fn reject(&mut self, reason: u8, present: u64) {
        self.rejects = self.rejects.saturating_add(1);
        self.last_reject = reason;
        self.present = present;
        self.generation = self.generation.wrapping_add(1);
    }

    pub fn note(&mut self, entry: usize, kind: i32, status: i32, slow: bool, present: u64) {
        let Some(slot) = self.entries.get_mut(entry) else {
            self.reject(7, present);
            return;
        };
        slot.count = slot.count.saturating_add(1);
        if slot.count == 1 {
            slot.kind = kind;
        }
        if !slot.have_status {
            slot.first_status = status;
            slot.have_status = true;
        }
        if slow {
            slot.slow = slot.slow.saturating_add(1);
        }
        self.ticks = self.ticks.saturating_add(1);
        self.present = present;
        self.generation = self.generation.wrapping_add(1);
    }

    pub fn text(&self, build_id: &str) -> String {
        let mode = if self.count_only {
            "count-only"
        } else {
            "normal"
        };
        let triggers = if self.main_armed && !self.count_only {
            "available"
        } else {
            "unavailable"
        };
        let mut text = format!(
            "build={build_id}\nmode={mode}\nmain_armed={armed}\ncut_in_installed={cut_in}\ntriggers={triggers}\ntracked_presents={present}\nticks={ticks}\nread_rejects={rejects}\nlast_reject={last}\n",
            armed = flag(self.main_armed),
            cut_in = flag(self.cut_in_installed),
            present = self.present,
            ticks = self.ticks,
            rejects = self.rejects,
            last = self.last_reject,
        );
        for (index, entry) in self.entries.iter().enumerate() {
            let status = if entry.have_status {
                entry.first_status.to_string()
            } else {
                "none".to_owned()
            };
            let kind = if entry.count == 0 {
                "none".to_owned()
            } else {
                entry.kind.to_string()
            };
            text.push_str(&format!(
                "entry{index}_count={count}\nentry{index}_kind={kind}\nentry{index}_first_status={status}\nentry{index}_slow={slow}\n",
                count = entry.count,
                slow = entry.slow,
            ));
        }
        text
    }
}

fn flag(value: bool) -> &'static str {
    if value {
        "true"
    } else {
        "false"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observation_snapshot_roundtrips_every_field() {
        use std::mem::{align_of, size_of};
        use ObserveState::*;
        assert_eq!(
            (size_of::<Observation>(), align_of::<Observation>()),
            (176, 8)
        );
        let cell = crate::hook_lock::SnapCell::new(Observation::idle());
        for (i, state) in [Idle, Observed, LookupMiss, Unmapped, Unloaded]
            .into_iter()
            .enumerate()
        {
            let next = Observation {
                generation: 0xa123_4567,
                module: u64::MAX,
                base: 1 << 63,
                symbol: u64::MAX / 3,
                offset: u64::MAX / 5,
                symbol_words: std::array::from_fn(|j| u32::MAX - j as u32),
                site_words: std::array::from_fn(|j| (1 << 31) + j as u32),
                lookup_ok: i == 0,
                symbol_readable: i == 1,
                site_readable: i == 2,
                offset_matches_cross_check: i == 3,
                state,
            };
            assert_eq!(cell.update(|obs| *obs = next), Some(()));
            assert_eq!(cell.read(), Some(next));
        }
    }

    #[test]
    fn observation_decode_rejects_words_encode_never_writes_without_a_panic() {
        use crate::hook_lock::Snapshot;
        let sample = Observation {
            state: ObserveState::Unloaded,
            lookup_ok: true,
            ..Observation::idle()
        };
        let good = sample.encode_snapshot();
        assert_eq!(Observation::decode_snapshot(&good), Some(sample));
        // The state tag, then each flag.
        for (byte, value) in [(0, 5), (0, u8::MAX), (1, 2), (2, 2), (3, 0x80), (4, 2)] {
            let mut words = good;
            let mut bytes = words[5].to_le_bytes();
            bytes[byte] = value;
            words[5] = u64::from_le_bytes(bytes);
            assert_eq!(Observation::decode_snapshot(&words), None, "flags byte {byte} = {value}");
        }
        for word in 0..32 {
            for bit in 0..64 {
                let mut flipped = good;
                flipped[word] ^= 1 << bit;
                std::hint::black_box(Observation::decode_snapshot(&flipped));
            }
        }
    }
    use crate::diagnostics::Code;

    fn words(fill: u32) -> [u32; WORD_COUNT] {
        let mut out = [0; WORD_COUNT];
        for (index, word) in out.iter_mut().enumerate() {
            *word = fill.wrapping_add(index as u32);
        }
        out
    }

    #[test]
    fn common_name_is_bounded_and_exact() {
        assert!(name_is_common(b"common\0"));
        assert!(name_is_common(b"common\0extra"));
        assert!(!name_is_common(b"common"));
        assert!(!name_is_common(b"common2\0"));
        assert!(!name_is_common(b"Common\0"));
        assert!(!name_is_common(&[0xff, 0xfe, 0xfd, 0xfc, 0xfb, 0xfa, 0]));
        assert!(CALL_LINE_SYMBOL.ends_with(&[0]));
        assert!(LOAD_MODULE_INTERNAL.ends_with(&[0]));
        assert!(UNLOAD_MODULE.ends_with(&[0]));
        assert_eq!(Code::ResolutionReport as u16, 78);
        assert_eq!(Code::FighterTransition as u16, 82);
    }

    #[test]
    fn failed_load_and_other_names_do_not_record() {
        let current = Observation::idle();
        let same = note_load(
            current,
            LoadView {
                module: 9,
                result: 1,
                name: b"common\0",
                base: Some(0x1000),
                symbol: Some(0x4250),
                symbol_words: None,
                site_words: None,
            },
        );
        assert_eq!(same, current);
        let other = note_load(
            current,
            LoadView {
                module: 9,
                result: 0,
                name: b"fighter\0",
                base: Some(0x1000),
                symbol: Some(0x4250),
                symbol_words: None,
                site_words: None,
            },
        );
        assert_eq!(other, current);
    }

    #[test]
    fn observed_load_keeps_both_word_windows_without_arming() {
        let symbol_words = words(0x10);
        let site_words = words(0x20);
        let next = note_load(
            Observation::idle(),
            LoadView {
                module: 0x50,
                result: 0,
                name: b"common\0",
                base: Some(0x1000),
                symbol: Some(0xaea0),
                symbol_words: Some(&symbol_words),
                site_words: Some(&site_words),
            },
        );
        assert_eq!(next.state, ObserveState::Observed);
        assert_eq!(next.offset, EXPORT_OFFSET);
        assert!(next.offset_matches_cross_check);
        assert_ne!(next.offset, SITE_OFFSET);
        assert_eq!(next.symbol_words, symbol_words);
        assert_eq!(next.site_words, site_words);
    }

    #[test]
    fn lookup_miss_unmapped_base_and_short_words_stay_disarmed() {
        let site = words(1);
        let miss = note_load(
            Observation::idle(),
            LoadView {
                module: 4,
                result: 0,
                name: b"common\0",
                base: Some(0x2000),
                symbol: None,
                symbol_words: None,
                site_words: Some(&site),
            },
        );
        assert_eq!(miss.state, ObserveState::LookupMiss);
        assert!(!miss.lookup_ok);
        assert!(miss.site_readable);
        assert!(!miss.offset_matches_cross_check);
        assert_eq!(miss.site_words, site);
        let short = [1u32, 2];
        let partial = note_load(
            Observation::idle(),
            LoadView {
                module: 4,
                result: 0,
                name: b"common\0",
                base: Some(0x2000),
                symbol: Some(0x2100),
                symbol_words: Some(&short),
                site_words: Some(&site),
            },
        );
        assert_eq!(partial.state, ObserveState::Unmapped);
        assert!(!partial.symbol_readable);
        assert_eq!(partial.offset, 0x100);
        let unmapped = note_load(
            Observation::idle(),
            LoadView {
                module: 4,
                result: 0,
                name: b"common\0",
                base: None,
                symbol: Some(0x2100),
                symbol_words: Some(&site),
                site_words: Some(&site),
            },
        );
        assert_eq!(unmapped.state, ObserveState::Unmapped);
        assert_eq!(unmapped.base, 0);
        assert_eq!(unmapped.module, 4);
    }

    #[test]
    fn unload_clears_only_the_tracked_module() {
        let symbol_words = words(3);
        let site_words = words(4);
        let loaded = note_load(
            Observation::idle(),
            LoadView {
                module: 8,
                result: 0,
                name: b"common\0",
                base: Some(0x3000),
                symbol: Some(0x3100),
                symbol_words: Some(&symbol_words),
                site_words: Some(&site_words),
            },
        );
        assert_eq!(note_unload(loaded, 9, 0), loaded);
        assert_eq!(note_unload(loaded, 8, 1), loaded);
        let cleared = note_unload(loaded, 8, 0);
        assert_eq!(cleared.state, ObserveState::Unloaded);
        assert_eq!(cleared.module, 0);
        assert_eq!(cleared.base, 0);
        assert_eq!(cleared.symbol_words, [0; WORD_COUNT]);
        assert_eq!(cleared.generation, loaded.generation + 1);
        let again = note_load(
            cleared,
            LoadView {
                module: 12,
                result: 0,
                name: b"common\0",
                base: Some(0x4000),
                symbol: Some(0xdea0),
                symbol_words: Some(&symbol_words),
                site_words: Some(&site_words),
            },
        );
        assert_eq!(again.state, ObserveState::Observed);
        assert_eq!(again.generation, cleared.generation + 1);
        assert!(again.offset_matches_cross_check);
    }

    #[test]
    fn main_guard_accepts_only_the_observed_pair() {
        assert_eq!(
            arm_plan(EXPORT_OFFSET, &EXPORT_GUARD, &SITE_GUARD),
            ArmPlan::Install
        );
        assert_eq!(
            arm_plan(SITE_OFFSET, &EXPORT_GUARD, &SITE_GUARD),
            ArmPlan::Reject("export_offset")
        );
        assert_eq!(
            arm_plan(EXPORT_OFFSET, &SITE_GUARD, &SITE_GUARD),
            ArmPlan::Reject("export_words")
        );
        let mut hooked = SITE_GUARD;
        hooked[0] = 0x1400_0001;
        assert_eq!(
            arm_plan(EXPORT_OFFSET, &EXPORT_GUARD, &hooked),
            ArmPlan::Reject("already_hooked")
        );
        assert!(site_already_hooked(0x5800_0051));
        assert!(!site_already_hooked(SITE_GUARD[0]));
        assert_ne!(SITE_GUARD, EXPORT_GUARD);
        assert_eq!(EXPORT_GUARD[3], 0xaa08_03f4);
        assert_eq!((EXPORT_GUARD[3] >> 16) & 0x1f, 8);
        assert_eq!(category_of(0), FIGHTER_CATEGORY);
        assert_eq!(category_of(0x1000_0000), 1);
        assert_ne!(category_of(0x1000_0000), FIGHTER_CATEGORY);
        assert_eq!(AGENT_BATTLE_OBJECT, 0x38);
        assert_eq!(AGENT_MODULE_ACCESSOR, 0x40);
        assert_eq!(OBJECT_MODULE_ACCESSOR, 0x20);
        assert_ne!(OBJECT_MODULE_ACCESSOR, AGENT_MODULE_ACCESSOR);
        assert_eq!(OBJECT_KIND, 0xc);
    }

    #[test]
    fn count_log_keeps_per_entry_aggregates() {
        let mut log = TickLog::idle();
        log.count_only = true;
        log.note(0, 0x21, 12, false, 4);
        log.note(0, 0x99, 40, true, 5);
        log.note(1, 0x59, 7, false, 5);
        log.reject(5, 6);
        assert_eq!(log.entries[0].count, 2);
        assert_eq!(log.entries[0].kind, 0x21);
        assert_eq!(log.entries[0].first_status, 12);
        assert_eq!(log.entries[0].slow, 1);
        assert_eq!(log.entries[1].count, 1);
        assert_eq!(log.ticks, 3);
        assert_eq!(log.rejects, 1);
        assert_eq!(log.present, 6);
        let text = log.text("build");
        assert!(text.contains("mode=count-only\n"));
        assert!(text.contains("triggers=unavailable\n"));
        assert!(text.contains("tracked_presents=6\n"));
        assert!(text.contains("entry0_count=2\n"));
        assert!(text.contains("entry0_kind=33\n"));
        assert!(text.contains("entry0_first_status=12\n"));
        assert!(text.contains("entry1_kind=89\n"));
        assert!(text.contains("read_rejects=1\n"));
    }
}
