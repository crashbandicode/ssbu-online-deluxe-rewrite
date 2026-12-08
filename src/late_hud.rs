//! TrainingRooms' late HUD step, Deluxe's side (2026-12-08). While the render
//! sequence relocates the fighter model work after the scene update,
//! TrainingRooms' collision shapes, drawn by the UI walk from the previous
//! sample, trail the models. TrainingRooms exports `SYMBOL`. When it accepts a
//! frame (`begin`, in the game's Draw job instead of the Training pass's Draw),
//! Deluxe holds that pass's Draw and close, has TrainingRooms redraw the shapes
//! for the new sample after the fighter work (`late`), recalculates the holder
//! it names, then draws and closes the pass itself. A held frame that does not reach the relocated work is
//! drawn without the redraw (`cancel`). Pure: Deluxe's copy of the table, its
//! acceptance and the per-site decisions; `runtime::late_hud` and
//! `runtime::render_sequence` run them.

/// The export's name, NUL-terminated for `nn::ro::LookupSymbol`. The symbol is
/// a function returning the table.
pub const SYMBOL: &[u8] = b"trainingrooms_late_hud_v1\0";
/// The only table version Deluxe calls.
pub const VERSION: u32 = 1;

/// TrainingRooms' table (`model::late_hud::LateHudV1` there), field for field.
#[repr(C)]
pub struct LateHudV1 {
    pub size: u32,
    pub version: u32,
    /// The Draw job, instead of the Training pass's Draw: 1 when TrainingRooms
    /// will redraw this frame late.
    pub begin: unsafe extern "C" fn(frame: u64) -> u32,
    /// The main thread after the relocated fighter work, before the Training
    /// pass is drawn: the UI holder whose layout was redrawn, or 0.
    pub late: unsafe extern "C" fn(frame: u64) -> usize,
    /// A begun frame is drawn without `late`.
    pub cancel: unsafe extern "C" fn(frame: u64),
}

/// A table is called only with this version and exactly this layout's size.
pub fn accepts(size: u32, version: u32) -> bool {
    version == VERSION && size as usize == core::mem::size_of::<LateHudV1>()
}

/// What the Training pass's close site (`main+0x374c418`) does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Close {
    /// The game's own close, here.
    Here,
    /// Keep the Draw and close for after the fighter work.
    Hold,
    /// The Draw was held but this frame does not relocate: cancel `frame`,
    /// draw, then close here.
    DrawHere { cancel: u64 },
}

/// `held` is the frame whose Draw the Draw job held, plus one (0 for none);
/// `frame` is this frame; `active` the frame's relocation latch.
pub fn close(held: u64, frame: u64, active: bool) -> Close {
    match held.checked_sub(1) {
        None => Close::Here,
        Some(begun) if begun == frame && active => Close::Hold,
        Some(begun) => Close::DrawHere { cancel: begun },
    }
}

/// What a held pass gets before it is drawn and closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Finish {
    /// TrainingRooms' redraw for the frame.
    Late(u64),
    /// No redraw; the frame is dropped.
    Cancel(u64),
}

/// A pass held for `held` reaches the point after the fighter work (`late`,
/// the frame that ran it) or is flushed on a frame that skipped that work
/// (`None`).
pub fn finish(held: u64, late: Option<u64>) -> Finish {
    if late == Some(held) {
        Finish::Late(held)
    } else {
        Finish::Cancel(held)
    }
}

/// Whether `holder` is one of the Training draw list's `holders` (the list
/// `main+0x3785da0` closes, at `manager + 0x18 + kind * 0x18`); 0 is none.
pub fn listed(holders: &[usize], holder: usize) -> bool {
    holder != 0 && holders.contains(&holder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn late_hud_table_matches_trainingrooms_v1() {
        let word = core::mem::size_of::<usize>();
        assert_eq!(core::mem::offset_of!(LateHudV1, begin), 8);
        assert_eq!(core::mem::offset_of!(LateHudV1, late), 8 + word);
        assert_eq!(core::mem::offset_of!(LateHudV1, cancel), 8 + 2 * word);
        assert_eq!(SYMBOL.last(), Some(&0));
        let size = core::mem::size_of::<LateHudV1>() as u32;
        assert!(accepts(size, 1));
        assert!(!accepts(size, 2), "another version is no interface");
        assert!(
            !accepts(size + 8, 1) && !accepts(size - 8, 1),
            "another layout is no interface"
        );
    }

    #[test]
    fn late_hud_close_holds_only_the_relocated_frame_it_began() {
        assert_eq!(close(0, 7, true), Close::Here, "nothing held: the game's close");
        assert_eq!(close(0, 7, false), Close::Here);
        assert_eq!(close(8, 7, true), Close::Hold);
        assert_eq!(
            close(8, 7, false),
            Close::DrawHere { cancel: 7 },
            "the latch came out inactive"
        );
        assert_eq!(
            close(7, 7, true),
            Close::DrawHere { cancel: 6 },
            "another frame's hold is still drawn"
        );
    }

    #[test]
    fn late_hud_recalculates_only_a_listed_holder() {
        assert!(listed(&[0x100, 0x200], 0x200));
        assert!(!listed(&[0x100, 0x200], 0x300), "a holder off the list");
        assert!(!listed(&[0x100, 0], 0), "0 is no redraw");
        assert!(!listed(&[], 0x100));
    }

    #[test]
    fn late_hud_finish_redraws_only_after_the_relocated_work_of_its_frame() {
        assert_eq!(finish(7, Some(7)), Finish::Late(7));
        assert_eq!(
            finish(7, None),
            Finish::Cancel(7),
            "teardown or inactive: drawn without the redraw"
        );
        assert_eq!(finish(7, Some(8)), Finish::Cancel(7));
    }
}
