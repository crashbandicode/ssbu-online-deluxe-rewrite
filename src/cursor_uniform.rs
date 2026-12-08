//! Private vertex/glyph ranges for one loaded fighter-cursor layout. The byte
//! budget applies to page-rounded GPU backing, not just to visible draws.
//! All layout walking and metadata allocation belong to the cold load path.

/// The stock eight-part geometry needs 88,064 bytes at 256-byte alignment if
/// both text panes have double passes, before material extensions. The next
/// power of two leaves room for extensions without mirroring any descriptor.
pub const LAYOUT_BUDGET: usize = 128 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reservation {
    /// Per-material extra vertex-uniform bytes, not the fragment reservation.
    Material { extension: usize },
    /// The initialized font draw buffer's double-pass bit, independent of
    /// whether this text happens to be visible or empty at load time.
    Glyph { double: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leaf {
    pub player: u8,
    pub pane: usize,
    pub resource: usize,
    pub reservation: Reservation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoadError {
    InvalidInventory,
    OverBudget,
    OutOfMemory,
}

/// A slot is qualified by the layout generation that owns this plan. Never
/// carry its CPU identities, offsets or GPU address to the next layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub player: u8,
    pub pane: usize,
    pub resource: usize,
    pub offset: u32,
    pub extent: u32,
    pub pass: u8,
}

#[derive(Debug)]
pub struct LayoutPlan {
    slots: Vec<Slot>,
    pub backing_bytes: usize,
}

/// Owned by one loader generation, including when a later mode switch reuses
/// the same layout. A new loader constructs a new admission even on address
/// reuse. Draw hooks only borrow an admitted plan; they never initiate load.
#[derive(Debug, Default)]
pub enum LayoutAdmission {
    #[default]
    Unmeasured,
    Native,
    Declined(LoadError),
    Planned(LayoutPlan),
}

impl LayoutAdmission {
    pub fn prepare(
        &mut self,
        relocated: bool,
        inventory: &impl Inventory,
        alignment: usize,
        page: usize,
        report: impl FnOnce(LoadError),
    ) {
        if !relocated || !matches!(self, Self::Unmeasured) {
            return;
        }
        *self = match LayoutPlan::load(true, inventory, alignment, page) {
            Ok(Some(plan)) => Self::Planned(plan),
            Ok(None) => Self::Native,
            Err(reason) => {
                report(reason);
                Self::Declined(reason)
            }
        };
    }

    pub fn plan(&self) -> Option<&LayoutPlan> {
        if let Self::Planned(plan) = self {
            Some(plan)
        } else {
            None
        }
    }

    /// Detach admitted metadata when leaving relocated mode. Its GPU owner
    /// must retire any outstanding recordings separately. Keep a refusal
    /// latched for this layout, even across a subsequent mode change.
    pub fn detach(&mut self) -> Option<LayoutPlan> {
        if !matches!(self, Self::Planned(_)) {
            return None;
        }
        match std::mem::take(self) {
            Self::Planned(plan) => Some(plan),
            _ => unreachable!(),
        }
    }
}

fn aligned(n: usize, align: usize) -> Result<usize, LoadError> {
    if !align.is_power_of_two() {
        return Err(LoadError::InvalidInventory);
    }
    Ok(n.checked_add(align - 1).ok_or(LoadError::OverBudget)? & !(align - 1))
}

/// A stable, synchronous walk of the loaded parts. Never enumerate from a
/// visibility-filtered draw list or a previous recording's offsets.
pub trait Inventory {
    fn visit(&self, emit: &mut dyn FnMut(Leaf) -> Result<(), LoadError>) -> Result<(), LoadError>;
}

fn pack(
    layout: &impl Inventory,
    uniform_alignment: usize,
    page_alignment: usize,
    mut output: impl FnMut(Slot) -> Result<(), LoadError>,
) -> Result<(usize, usize), LoadError> {
    if !uniform_alignment.is_power_of_two() || !page_alignment.is_power_of_two() {
        return Err(LoadError::InvalidInventory);
    }
    let mut cursor = 0usize;
    let mut count = 0;
    layout.visit(&mut |leaf| {
        if leaf.pane == 0 || leaf.resource == 0 || leaf.player >= 8 {
            return Err(LoadError::InvalidInventory);
        }
        let (extent, passes) = match leaf.reservation {
            Reservation::Material { extension } => (
                560usize
                    .checked_add(extension)
                    .ok_or(LoadError::OverBudget)?,
                1,
            ),
            Reservation::Glyph { double } => (128, 1 + u8::from(double)),
        };
        let stride = aligned(extent, uniform_alignment)?;
        for pass in 0..passes {
            let start = cursor;
            cursor = cursor.checked_add(stride).ok_or(LoadError::OverBudget)?;
            // Limit the whole layout's backing before allocating a slot table.
            if cursor > LAYOUT_BUDGET {
                return Err(LoadError::OverBudget);
            }
            output(Slot {
                player: leaf.player,
                pane: leaf.pane,
                resource: leaf.resource,
                offset: start as u32,
                extent: extent as u32,
                pass,
            })?;
            count += 1;
        }
        Ok(())
    })?;
    let backing = aligned(cursor, page_alignment)?;
    if backing > LAYOUT_BUDGET {
        return Err(LoadError::OverBudget);
    }
    Ok((backing, count))
}

impl LayoutPlan {
    /// No callbacks or allocations on the native-only path. An error yields
    /// no usable slots; the caller must keep the whole layout on native binds.
    pub fn load(
        relocated_mode: bool,
        inventory: &impl Inventory,
        uniform_alignment: usize,
        page_alignment: usize,
    ) -> Result<Option<Self>, LoadError> {
        if !relocated_mode {
            return Ok(None);
        }
        let size = pack(inventory, uniform_alignment, page_alignment, |_| Ok(()))?;
        if size.1 == 0 {
            return Ok(None);
        }
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(size.1)
            .map_err(|_| LoadError::OutOfMemory)?;
        let actual = pack(inventory, uniform_alignment, page_alignment, |slot| {
            if slots.len() == size.1 {
                return Err(LoadError::InvalidInventory);
            }
            slots.push(slot);
            Ok(())
        })?;
        if size != actual {
            return Err(LoadError::InvalidInventory);
        }
        slots.sort_unstable_by_key(|s| (s.pane, s.resource, s.pass));
        if slots
            .windows(2)
            .any(|w| (w[0].pane, w[0].resource, w[0].pass) == (w[1].pane, w[1].resource, w[1].pass))
        {
            return Err(LoadError::InvalidInventory);
        }
        Ok(Some(Self {
            slots,
            backing_bytes: size.0,
        }))
    }

    pub fn slot(&self, pane: usize, resource: usize, pass: u8) -> Option<&Slot> {
        self.slots
            .binary_search_by_key(&(pane, resource, pass), |s| (s.pane, s.resource, s.pass))
            .ok()
            .map(|i| &self.slots[i])
    }

    /// Requested table storage, excluding provider/allocator overhead.
    pub fn table_bytes(&self) -> usize {
        self.slots.capacity() * std::mem::size_of::<Slot>()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl<const N: usize> Inventory for [Leaf; N] {
        fn visit(
            &self,
            emit: &mut dyn FnMut(Leaf) -> Result<(), LoadError>,
        ) -> Result<(), LoadError> {
            self.iter().copied().try_for_each(emit)
        }
    }

    fn mat(resource: usize, extension: usize) -> Leaf {
        Leaf {
            player: 0,
            pane: 1,
            resource,
            reservation: Reservation::Material { extension },
        }
    }

    #[test]
    fn material_extensions_and_glyph_passes_keep_separate_ranges() {
        let layout = [
            mat(4, 220),
            Leaf {
                player: 1,
                pane: 2,
                resource: 5,
                reservation: Reservation::Glyph { double: true },
            },
            mat(6, 0),
        ];
        let plan = LayoutPlan::load(true, &layout, 256, 4096).unwrap().unwrap();
        assert_eq!(plan.backing_bytes, 4096);
        for (pane, object, pass, start, len) in [
            (1, 4, 0, 0, 780),
            (2, 5, 0, 1024, 128),
            (2, 5, 1, 1280, 128),
            (1, 6, 0, 1536, 560),
        ] {
            let slot = plan.slot(pane, object, pass).unwrap();
            assert_eq!((slot.offset, slot.extent), (start, len));
        }
        assert!(plan.slot(2, 5, 2).is_none());
    }

    #[test]
    fn budget_is_inclusive_and_refuses_the_whole_layout() {
        let full = mat(4, LAYOUT_BUDGET - 560);
        assert_eq!(
            LayoutPlan::load(true, &[full], 256, 4096)
                .unwrap()
                .unwrap()
                .backing_bytes,
            LAYOUT_BUDGET
        );
        assert!(matches!(
            LayoutPlan::load(true, &[mat(5, 0), full], 256, 4096),
            Err(LoadError::OverBudget)
        ));
        assert!(matches!(
            LayoutPlan::load(true, &[mat(5, 0)], 256, LAYOUT_BUDGET * 2),
            Err(LoadError::OverBudget)
        ));
    }

    #[test]
    fn vanilla_never_visits_layout_or_requests_memory() {
        struct Never;
        impl Inventory for Never {
            fn visit(
                &self,
                _: &mut dyn FnMut(Leaf) -> Result<(), LoadError>,
            ) -> Result<(), LoadError> {
                panic!("native-only load visited cursor reservations")
            }
        }
        assert!(LayoutPlan::load(false, &Never, 0, 0).unwrap().is_none());
    }

    #[test]
    fn invalid_alignment_or_size_cannot_wrap() {
        assert_eq!(
            LayoutPlan::load(true, &[], 0, 4096).unwrap_err(),
            LoadError::InvalidInventory
        );
        for (ext, align, page, error) in [
            (0, 0, 4096, LoadError::InvalidInventory),
            (0, 256, 96, LoadError::InvalidInventory),
            (usize::MAX, 256, 4096, LoadError::OverBudget),
            (usize::MAX - 560, 256, 4096, LoadError::OverBudget),
        ] {
            assert_eq!(
                LayoutPlan::load(true, &[mat(4, ext)], align, page).unwrap_err(),
                error
            );
        }
        assert_eq!(
            LayoutPlan::load(true, &[mat(4, 0); 2], 256, 4096).unwrap_err(),
            LoadError::InvalidInventory
        );
    }

    #[test]
    fn over_budget_generation_reports_once_and_exposes_no_private_slots() {
        let mut reports = 0;
        let bad = [mat(7, 0), mat(9, LAYOUT_BUDGET - 560)];
        for _generation in 0..2 {
            let mut state = LayoutAdmission::default();
            for mode in [false, true, true, false, true] {
                state.prepare(mode, &bad, 256, 4096, |e| {
                    assert_eq!(e, LoadError::OverBudget);
                    reports += 1;
                });
                assert!(state.plan().is_none());
                assert!(state.detach().is_none());
            }
        }
        assert_eq!(reports, 2);
    }
}
