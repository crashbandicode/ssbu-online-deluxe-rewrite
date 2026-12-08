//! Walk the eight ordinary player parts owned by the 13.0.5 cursor loader.
//! Borrow the tree only while the loader owns it. No visibility/alpha test:
//! children which do not draw on this frame still need a reservation.

use crate::cursor_uniform::{Inventory, LayoutPlan, Leaf, LoadError, Reservation, Slot};

type Result<T> = std::result::Result<T, LoadError>;
const INVALID: LoadError = LoadError::InvalidInventory;
const PART: usize = 0x4f3_f928;
const FONT_FIELD: usize = 0x148;

/// The caller supplies guarded reads in one stable, synchronous load epoch.
/// A query that cannot read the *entire* span must return `false`.
pub trait LayoutMemory {
    fn read(&self, address: usize, into: &mut [u8]) -> bool;
}

pub struct LoadedParts<'a, M> {
    pub memory: &'a M,
    pub text_base: usize,
    /// x20 after the eight ordinary parts have finished initialization at
    /// main+0x1b97248. The following 22 marker records are a separate family.
    pub controller: usize,
}

fn address(base: usize, offset: usize) -> Result<usize> {
    if base < 0x10000 || !base.is_multiple_of(8) {
        return Err(INVALID);
    }
    base.checked_add(offset).ok_or(INVALID)
}

impl<M: LayoutMemory> LoadedParts<'_, M> {
    fn bytes<const N: usize>(&self, base: usize, offset: usize) -> Result<[u8; N]> {
        let at = address(base, offset)?;
        at.checked_add(N).ok_or(INVALID)?;
        let mut b = [0; N];
        self.memory.read(at, &mut b).then_some(b).ok_or(INVALID)
    }

    fn word(&self, base: usize, offset: usize) -> Result<usize> {
        usize::try_from(u64::from_le_bytes(self.bytes(base, offset)?)).map_err(|_| INVALID)
    }

    fn kind(&self, pane: usize) -> Result<usize> {
        self.word(pane, 0)?
            .checked_sub(self.text_base)
            .ok_or(INVALID)
    }

    fn material(&self, pane: usize, player: u8, resource: usize) -> Result<Leaf> {
        // main+0x5655c and +0x56884 agree on vertex bytes: 560 + extension[0].
        let extra = self.word(resource, 0x38)?;
        let extension = if extra == 0 {
            0
        } else {
            u32::from_le_bytes(self.bytes(extra, 0)?) as usize
        };
        Ok(Leaf {
            player,
            pane,
            resource,
            reservation: Reservation::Material { extension },
        })
    }

    fn emit_pane(
        &self,
        pane: usize,
        player: u8,
        emit: &mut dyn FnMut(Leaf) -> Result<()>,
    ) -> Result<()> {
        // The special draw at +0x594c0 uses an external effect object. Do not
        // mistake a partial inventory for a valid one on an unknown path.
        if self.bytes::<1>(pane, 0x62)?[0] & 2 != 0 {
            return Err(INVALID);
        }
        // Compare relocated vtable address points, not just a shared DrawSelf.
        // Every accepted traversal is +0x59450 (self, then the children list).
        match self.kind(pane)? {
            0x4f3_f810 | PART | 0x4f4_0058 => Ok(()),
            0x4f3_fa38 | 0x524_0748 => emit(self.material(pane, player, self.word(pane, 0xd8)?)?),
            0x4f3_ff48 | 0x524_1540 => {
                emit(self.material(pane, player, self.word(pane, 0x118)?)?)?;
                // +0x6858c..0x685d0: signed count, each 16-byte entry owns
                // a material pointer at +8, independent of frame visibility.
                let count = self.bytes::<1>(pane, 0x109)?[0] as i8;
                if count < 0 {
                    return Err(INVALID);
                }
                if count != 0 {
                    let frames = self.word(pane, 0x110)?;
                    for i in 0..count as usize {
                        emit(self.material(pane, player, self.word(frames, 16 * i + 8)?)?)?;
                    }
                }
                Ok(())
            }
            0x4f3_fc60 | 0x524_1320 => {
                // +0x63ac4 installs the buffer, +0x78fd0 initializes it from
                // pane flags, +0x791b0 reads its actual single/double mode.
                let font = self.word(pane, FONT_FIELD)?;
                let double = match self.bytes::<1>(font, 0xb9)?[0] {
                    0 => false,
                    1 => true,
                    _ => return Err(INVALID),
                };
                emit(Leaf {
                    player,
                    pane,
                    resource: address(pane, FONT_FIELD)?,
                    reservation: Reservation::Glyph { double },
                })
            }
            _ => Err(INVALID),
        }
    }

    /// Walk +0x59508's intrusive list without recursion or a scratch table.
    /// On a stable list, checking the inverse edge at each step prevents
    /// entering a sibling cycle disconnected from the sentinel. Parent checks
    /// and excluding a return to root on descent do the same for ancestry.
    fn subtree(
        &self,
        root: usize,
        player: u8,
        emit: &mut dyn FnMut(Leaf) -> Result<()>,
    ) -> Result<()> {
        let mut pane = root;
        'visit: loop {
            self.emit_pane(pane, player, emit)?;
            let head = address(pane, 0x20)?;
            let first = self.word(head, 8)?;
            if self.word(first, 0)? != head {
                return Err(INVALID);
            }
            if first != head {
                let child = first.checked_sub(8).ok_or(INVALID)?;
                if child == root || self.word(child, 0x18)? != pane {
                    return Err(INVALID);
                }
                pane = child;
                continue;
            }
            loop {
                if pane == root {
                    return Ok(());
                }
                let parent = self.word(pane, 0x18)?;
                let next = self.word(pane, 0x10)?;
                if self.word(next, 0)? != address(pane, 8)? {
                    return Err(INVALID);
                }
                if next == address(parent, 0x20)? {
                    pane = parent;
                } else {
                    pane = next.checked_sub(8).ok_or(INVALID)?;
                    if pane == root || self.word(pane, 0x18)? != parent {
                        return Err(INVALID);
                    }
                    continue 'visit;
                }
            }
        }
    }
}

impl<M: LayoutMemory> Inventory for LoadedParts<'_, M> {
    fn visit(&self, emit: &mut dyn FnMut(Leaf) -> Result<()>) -> Result<()> {
        for player in 0..8u8 {
            // +0x1b95d94 saves controller+0x20 for P1. Each following call
            // advances 0x1b0 to P8 (+0xbf0). +0x1b976e8 loads the pane from
            // the current record's handle, whose target may be absent.
            let holder = self.word(self.controller, 0x30 + 0x1b0 * usize::from(player))?;
            let part = self.word(holder, 0)?;
            if part == 0 {
                continue;
            }
            let mut name = *b"set_cursor_p1\0";
            name[12] += player;
            if self.kind(part)? != PART || self.bytes(part, 0xb0)? != name {
                return Err(INVALID);
            }
            self.subtree(part, player, emit)?;
        }
        Ok(())
    }
}

/// Resolve a glyph against the *current* native text pane field, not a font
/// address retained by a prior draw. +0x63b9c clears that field before it can
/// be repopulated. A pass-count change is a change of reservation topology.
pub fn glyph_slot(
    plan: &LayoutPlan,
    pane: usize,
    installed: usize,
    drawn: usize,
    double: bool,
    pass: u8,
) -> Option<&Slot> {
    let field = address(pane, FONT_FIELD).ok()?;
    if installed == 0 || installed != drawn || double != plan.slot(pane, field, 1).is_some() {
        return None;
    }
    plan.slot(pane, field, pass)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cursor_uniform::LAYOUT_BUDGET;
    use std::collections::BTreeMap;

    const BASE: usize = 0x8000_0000;
    const OWNER: usize = 0x10000;
    const ROOT: usize = 0x20000;
    const WINDOW: usize = 0x30100;
    const TEXT: usize = 0x30800;
    const DRAWBUF: usize = 0x38000;
    const FRAMES: usize = 0x40000;
    const MAT: usize = 0x50000;
    const EXT: usize = 0x60000;

    /// Unwritten fields are unmapped (including every pane's visibility).
    #[derive(Default)]
    struct Image(BTreeMap<usize, u8>);
    impl LayoutMemory for Image {
        fn read(&self, at: usize, out: &mut [u8]) -> bool {
            for (i, v) in out.iter_mut().enumerate() {
                let Some(b) = self.0.get(&(at + i)) else {
                    return false;
                };
                *v = *b;
            }
            true
        }
    }
    impl Image {
        fn put(&mut self, at: usize, data: &[u8]) {
            self.0
                .extend(data.iter().copied().enumerate().map(|(i, b)| (at + i, b)));
        }
        fn ptr(&mut self, at: usize, word: usize) {
            self.put(at, &(word as u64).to_le_bytes());
        }
        fn node(&mut self, at: usize, kind: usize) {
            self.ptr(at, BASE + kind);
            self.ptr(at + 0x20, at + 0x20);
            self.ptr(at + 0x28, at + 0x20);
            self.put(at + 0x62, &[0]);
        }
        fn children(&mut self, parent: usize, members: &[usize]) {
            let head = parent + 0x20;
            let mut prev = head;
            for &p in members {
                self.ptr(prev + 8, p + 8);
                self.ptr(p + 8, prev);
                self.ptr(p + 0x18, parent);
                prev = p + 8;
            }
            self.ptr(prev + 8, head);
            self.ptr(head, prev);
        }
        fn tree() -> Self {
            let mut m = Self::default();
            for i in 0..8 {
                let h = 0x18000 + 0x20 * i;
                let r = ROOT + 0x300 * i;
                m.ptr(OWNER + 0x30 + 0x1b0 * i, h);
                m.ptr(h, r);
                m.node(r, PART);
                m.put(r + 0xb0, format!("set_cursor_p{}\0", i + 1).as_bytes());
            }
            m.node(WINDOW, 0x524_1540);
            m.node(TEXT, 0x524_1320);
            m.children(ROOT + 7 * 0x300, &[WINDOW, TEXT]);
            m.ptr(WINDOW + 0x118, MAT);
            m.put(WINDOW + 0x109, &[2]);
            m.ptr(WINDOW + 0x110, FRAMES);
            for i in 0..2 {
                m.ptr(FRAMES + 8 + 16 * i, MAT + 0x100 * (i + 1));
            }
            m.ptr(MAT + 0x38, 0);
            m.ptr(MAT + 0x138, 0);
            m.ptr(MAT + 0x238, EXT);
            m.put(EXT, &300u32.to_le_bytes());
            m.ptr(TEXT + FONT_FIELD, DRAWBUF);
            m.put(DRAWBUF + 0xb9, &[1]);
            m
        }
        fn inventory(&self) -> LoadedParts<'_, Self> {
            LoadedParts {
                memory: self,
                text_base: BASE,
                controller: OWNER,
            }
        }
        fn plan(&self) -> Result<LayoutPlan> {
            LayoutPlan::load(true, &self.inventory(), 256, 4096)?.ok_or(INVALID)
        }
    }

    #[test]
    fn walks_hidden_p8_window_frames_and_distinct_text_passes() {
        let mut m = Image::tree();
        let plan = m.plan().unwrap();
        let p = plan.slot(WINDOW, MAT + 0x200, 0).unwrap();
        assert_eq!((p.player, p.offset, p.extent), (7, 1536, 860));
        assert_eq!(
            glyph_slot(&plan, TEXT, DRAWBUF, DRAWBUF, true, 1)
                .unwrap()
                .offset,
            2816
        );
        assert_eq!(plan.backing_bytes, 4096);
        // A previously invisible frame alone can take the whole layout over.
        m.put(EXT, &(LAYOUT_BUDGET as u32).to_le_bytes());
        assert_eq!(m.plan().unwrap_err(), LoadError::OverBudget);
    }

    #[test]
    fn glyph_identity_follows_live_pane_field_and_requires_same_topology() {
        let m = Image::tree();
        let p = m.plan().unwrap();
        let replaced = DRAWBUF + 0x800;
        assert!(glyph_slot(&p, TEXT, 0, DRAWBUF, true, 0).is_none());
        assert!(glyph_slot(&p, TEXT, replaced, DRAWBUF, true, 0).is_none());
        assert!(glyph_slot(&p, TEXT, replaced, replaced, false, 0).is_none());
        assert_ne!(
            glyph_slot(&p, TEXT, replaced, replaced, true, 1)
                .unwrap()
                .offset,
            glyph_slot(&p, TEXT, replaced, replaced, true, 0)
                .unwrap()
                .offset
        );
    }

    #[test]
    fn incomplete_tree_or_wrong_native_owner_refuses_entire_layout() {
        let corrupt: [fn(&mut Image); 7] = [
            |m| m.ptr(TEXT + 0x10, TEXT + 8), // cycle must not hang
            |m| m.ptr(WINDOW + 0x18, ROOT),   // wrong parent
            |m| m.ptr(TEXT + FONT_FIELD, 0),
            |m| m.ptr(TEXT, BASE + 0x100), // unknown drawing class
            |m| m.put(WINDOW + 0x109, &[255]),
            |m| m.put(ROOT + 0xb0, b"set_cursor_p2\0"),
            |m| {
                m.0.remove(&(EXT + 3));
            }, // truncated material extension
        ];
        for edit in corrupt {
            let mut m = Image::tree();
            edit(&mut m);
            assert_eq!(m.plan().unwrap_err(), INVALID);
        }
    }
}
