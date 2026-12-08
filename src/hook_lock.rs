//! Hook-safe shared state (ssbu-mod-playbook WORKFLOW, "Hooks never wait on a
//! plugin thread"). Nothing here blocks a game hook, and nothing allocates:
//!
//! - [`TryLock`]: a mutex made of one atomic flag. Hooks only try it
//!   ([`try_take`] counts a busy try for the status file); plugin threads may
//!   [`TryLock::lock`], which retries and sleeps between tries. Its API is
//!   `std::sync::Mutex`'s (`lock` gives a `LockResult`, `try_lock` a
//!   `TryLockResult`), so a static changes type without its callers changing.
//!   Unlike Horizon's std mutex it is not boxed on first use, so taking it
//!   never reaches the allocator.
//! - [`SnapCell`]: a small `Copy` value that game threads update with a
//!   compare-and-swap of whole copies. A thread preempted mid-update holds
//!   nothing the others need; an update retries only because another one
//!   succeeded.
//!
//! `tests/hook_locks.rs` checks the source (no hook reaches a blocking
//! `.lock()`), `tools/hook_wait_check.py` the built ELF (no hook reaches a
//! wait; no per-frame hook reaches the allocator).

use std::cell::UnsafeCell;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{fence, AtomicBool, AtomicU64, Ordering};
use std::sync::{LockResult, TryLockError, TryLockResult};

static SKIPPED: AtomicU64 = AtomicU64::new(0);

/// A mutex no hook waits on: one flag, taken by compare-and-swap.
pub struct TryLock<T> {
    taken: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: the flag gives one guard at a time, as a mutex does.
unsafe impl<T: Send> Sync for TryLock<T> {}
unsafe impl<T: Send> Send for TryLock<T> {}

pub struct TryGuard<'a, T> {
    lock: &'a TryLock<T>,
}

impl<T> TryLock<T> {
    pub const fn new(value: T) -> Self {
        Self {
            taken: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    fn take(&self) -> Option<TryGuard<'_, T>> {
        self.taken
            .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_ok()
            // Built only on success: a guard dropped on a failed take would
            // release another holder's flag.
            .then(|| TryGuard { lock: self })
    }

    /// Any thread, hooks included: the guard, or `WouldBlock` while another
    /// thread holds it. Never `Poisoned`.
    pub fn try_lock(&self) -> TryLockResult<TryGuard<'_, T>> {
        self.take().ok_or(TryLockError::WouldBlock)
    }

    /// Plugin threads only: tries until free, yielding and then sleeping a
    /// millisecond between tries. Never `Err`.
    pub fn lock(&self) -> LockResult<TryGuard<'_, T>> {
        let mut tries = 0u32;
        loop {
            if let Some(guard) = self.take() {
                return Ok(guard);
            }
            tries = tries.saturating_add(1);
            if tries < 64 {
                std::thread::yield_now();
            } else {
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
        }
    }
}

impl<T> Deref for TryGuard<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        // SAFETY: the guard is the only holder of the flag.
        unsafe { &*self.lock.value.get() }
    }
}

impl<T> DerefMut for TryGuard<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: the guard is the only holder of the flag.
        unsafe { &mut *self.lock.value.get() }
    }
}

impl<T> Drop for TryGuard<'_, T> {
    fn drop(&mut self) {
        self.lock.taken.store(false, Ordering::Release);
    }
}

/// The guard, or `None` while another thread holds the lock: the hook leaves
/// its work for its next call and the miss is counted for the status file.
pub fn try_take<T>(lock: &TryLock<T>) -> Option<TryGuard<'_, T>> {
    let guard = lock.take();
    if guard.is_none() {
        note_skipped();
    }
    guard
}

/// A hook that left work undone because shared state was busy.
pub fn note_skipped() {
    SKIPPED.fetch_add(1, Ordering::Relaxed);
}

/// Hook-side takes and updates that found their state busy since boot.
pub fn skipped() -> u64 {
    SKIPPED.load(Ordering::Relaxed)
}

/// Copies a [`SnapCell`] keeps: more than the threads that can update it at
/// once (the game's main, render and task worker threads, and plugin threads),
/// so a free one is always there.
const SLOTS: usize = 16;
const READ_TRIES: usize = 64;
const UPDATE_TRIES: usize = 256;

/// A snapshot is published as initialized integers, never as the object bytes
/// of a `Copy` (which can include padding or an inactive enum payload).
/// `decode_snapshot` runs only on a consistent copy of published words, after
/// the cell's sequence check. For a tag, flag or length `encode_snapshot` does
/// not write it returns `None`, never panics, so no typed value is built from
/// one.
pub trait Snapshot<const W: usize>: Copy {
    fn encode_snapshot(&self) -> [u64; W];
    fn decode_snapshot(words: &[u64; W]) -> Option<Self>;
}

/// A `bool` that `encode_snapshot` wrote as 0 or 1; any other word is `None`.
pub const fn decode_flag(word: u64) -> Option<bool> {
    match word {
        0 => Some(false),
        1 => Some(true),
        _ => None,
    }
}

/// A snapshot encoded in `W` words that any thread reads and updates
/// without a lock. Each update copies the current value, changes the copy in
/// a free slot and publishes it with one compare-and-swap of `current`; reads
/// check the slot's sequence count around their copy.
///
/// An update closure may run more than once (when another update wins the
/// race), so it must keep its effects in the value; the caller acts on the
/// result after `update` returns. `read` and `update` give `None` only after
/// [`READ_TRIES`] / [`UPDATE_TRIES`] lost races in a row, or with every slot
/// taken; both are counted in [`skipped`]. An update whose value does not
/// encode to words that decode back to that same encoding publishes nothing
/// and gives a counted `None` at once, so every published encoding decodes.
pub struct SnapCell<T: Snapshot<W>, const W: usize> {
    initial: T,
    /// 0 until the first update; then `version << 8 | slot`.
    current: AtomicU64,
    claimed: [AtomicBool; SLOTS],
    seq: [AtomicU64; SLOTS],
    words: [[AtomicU64; W]; SLOTS],
}

impl<T: Snapshot<W>, const W: usize> SnapCell<T, W> {
    pub const fn new(initial: T) -> Self {
        Self {
            initial,
            current: AtomicU64::new(0),
            claimed: [const { AtomicBool::new(false) }; SLOTS],
            seq: [const { AtomicU64::new(0) }; SLOTS],
            words: [const { [const { AtomicU64::new(0) }; W] }; SLOTS],
        }
    }

    /// The value published as `current`, if one read of it was consistent.
    fn read_at(&self, current: u64) -> Option<T> {
        if current == 0 {
            return Some(self.initial);
        }
        let slot = (current & 0xff) as usize;
        let before = self.seq[slot].load(Ordering::Acquire);
        if before & 1 == 1 {
            return None;
        }
        let mut buf = [0u64; W];
        for (word, cell) in buf.iter_mut().zip(&self.words[slot]) {
            *word = cell.load(Ordering::Relaxed);
        }
        fence(Ordering::Acquire);
        if self.seq[slot].load(Ordering::Relaxed) != before
            || self.current.load(Ordering::Relaxed) != current
        {
            return None;
        }
        // `update` publishes only encodings that decode; a `None` here is
        // retried as a lost race, never unwrapped.
        T::decode_snapshot(&buf)
    }

    fn write_slot(&self, slot: usize, words: &[u64; W]) {
        let seq = self.seq[slot].load(Ordering::Relaxed);
        self.seq[slot].store(seq.wrapping_add(1), Ordering::Relaxed);
        fence(Ordering::Release);
        for (cell, &word) in self.words[slot].iter().zip(words) {
            cell.store(word, Ordering::Relaxed);
        }
        self.seq[slot].store(seq.wrapping_add(2), Ordering::Release);
    }

    pub fn read(&self) -> Option<T> {
        for _ in 0..READ_TRIES {
            if let Some(value) = self.read_at(self.current.load(Ordering::Acquire)) {
                return Some(value);
            }
            std::hint::spin_loop();
        }
        note_skipped();
        None
    }

    pub fn update<R>(&self, mut change: impl FnMut(&mut T) -> R) -> Option<R> {
        // One free slot for every attempt of this update.
        let Some(slot) = (0..SLOTS).find(|&slot| {
            self.claimed[slot]
                .compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed)
                .is_ok()
        }) else {
            note_skipped();
            return None;
        };
        for attempt in 0..UPDATE_TRIES {
            let current = self.current.load(Ordering::Acquire);
            if let Some(mut next) = self.read_at(current) {
                let out = change(&mut next);
                let words = next.encode_snapshot();
                if T::decode_snapshot(&words).is_none_or(|back| back.encode_snapshot() != words) {
                    break;
                }
                self.write_slot(slot, &words);
                let version = (current >> 8).wrapping_add(1).max(1);
                if self
                    .current
                    .compare_exchange(current, version << 8 | slot as u64, Ordering::AcqRel, Ordering::Acquire)
                    .is_ok()
                {
                    if current != 0 {
                        self.claimed[(current & 0xff) as usize].store(false, Ordering::Release);
                    }
                    return Some(out);
                }
            }
            // Another update won; a short pause before the next attempt keeps
            // racing updaters from failing each other in lockstep.
            for _ in 0..(1u32 << attempt.min(8)) {
                std::hint::spin_loop();
            }
        }
        self.claimed[slot].store(false, Ordering::Release);
        note_skipped();
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_busy_lock_is_skipped_and_counted_and_a_free_one_is_taken() {
        static LOCK: TryLock<u32> = TryLock::new(7);
        let before = skipped();
        let held = LOCK.lock().unwrap();
        assert!(std::thread::scope(|s| s.spawn(|| try_take(&LOCK).is_none()).join().unwrap()));
        assert!(matches!(LOCK.try_lock(), Err(TryLockError::WouldBlock)));
        assert!(skipped() > before);
        drop(held);
        assert_eq!(try_take(&LOCK).map(|g| *g), Some(7));
    }

    #[test]
    fn a_plugin_thread_lock_waits_for_the_holder_and_excludes() {
        static LOCK: TryLock<u64> = TryLock::new(0);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    for _ in 0..2_000 {
                        let mut guard = LOCK.lock().unwrap();
                        let seen = *guard;
                        std::hint::spin_loop();
                        *guard = seen + 1;
                    }
                });
            }
        });
        assert_eq!(*LOCK.lock().unwrap(), 8_000);
    }

    #[repr(C)]
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Pair {
        a: u64,
        b: u64,
        tag: u64,
    }

    impl Snapshot<3> for Pair {
        fn encode_snapshot(&self) -> [u64; 3] {
            [self.a, self.b, self.tag]
        }
        fn decode_snapshot(&[a, b, tag]: &[u64; 3]) -> Option<Self> {
            Some(Self { a, b, tag })
        }
    }

    impl Snapshot<1> for u64 {
        fn encode_snapshot(&self) -> [u64; 1] {
            [*self]
        }
        fn decode_snapshot(&[value]: &[u64; 1]) -> Option<Self> {
            Some(value)
        }
    }

    /// Decodes only words below 100, and those modulo 50: 150 does not decode
    /// and 60 decodes to a value that encodes as 10.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Small(u64);

    impl Snapshot<1> for Small {
        fn encode_snapshot(&self) -> [u64; 1] {
            [self.0]
        }
        fn decode_snapshot(&[word]: &[u64; 1]) -> Option<Self> {
            (word < 100).then_some(Self(word % 50))
        }
    }

    #[test]
    fn an_update_publishes_only_an_encoding_that_decodes_back_to_itself() {
        let cell = SnapCell::<Small, 1>::new(Small(1));
        assert_eq!(cell.update(|v| v.0 = 7), Some(()));
        let before = skipped();
        let mut runs = 0;
        assert_eq!(cell.update(|v| {
            runs += 1;
            v.0 = 150;
        }), None);
        assert_eq!(cell.update(|v| {
            runs += 1;
            v.0 = 60;
        }), None);
        // Refused at once, not retried, and counted.
        assert_eq!(runs, 2);
        assert!(skipped() >= before + 2);
        assert_eq!(cell.read(), Some(Small(7)));
        assert_eq!(cell.update(|v| v.0 += 1), Some(()));
        assert_eq!(cell.read(), Some(Small(8)));
    }

    #[test]
    fn published_words_that_do_not_decode_give_a_bounded_none_without_a_panic() {
        let cell = SnapCell::<Small, 1>::new(Small(1));
        // Words no update publishes, made current directly.
        cell.claimed[3].store(true, Ordering::Release);
        cell.write_slot(3, &[150]);
        cell.current.store(1 << 8 | 3, Ordering::Release);
        let before = skipped();
        assert_eq!(cell.read(), None);
        let mut runs = 0;
        assert_eq!(cell.update(|_| runs += 1), None);
        assert_eq!(runs, 0);
        assert!(skipped() >= before + 2);
    }

    #[test]
    fn a_cell_starts_at_its_initial_value_and_keeps_each_update() {
        let cell: SnapCell<Pair, 3> = SnapCell::new(Pair { a: 1, b: 2, tag: 3 });
        assert_eq!(cell.read(), Some(Pair { a: 1, b: 2, tag: 3 }));
        assert_eq!(cell.update(|p| {
            p.a += 10;
            p.a
        }), Some(11));
        assert_eq!(cell.read(), Some(Pair { a: 11, b: 2, tag: 3 }));
    }

    #[test]
    fn concurrent_updates_lose_nothing_and_reads_never_tear() {
        static CELL: SnapCell<Pair, 3> = SnapCell::new(Pair { a: 0, b: 0, tag: 0 });
        let mut commits = std::thread::scope(|s| {
            let writers: Vec<_> = (0..8).map(|_| {
                s.spawn(|| {
                    let mut commits = Vec::new();
                    // A bounded None did not commit. Retry at this test caller until all
                    // 5,000 logical increments have an acknowledgement.
                    while commits.len() < 5_000 {
                        if let Some(seq) = CELL.update(|p| {
                            p.a += 1;
                            p.b += 2;
                            p.a
                        }) {
                            commits.push(seq);
                        } else {
                            std::thread::yield_now();
                        }
                    }
                    commits
                })
            }).collect();
            s.spawn(|| {
                for _ in 0..20_000 {
                    if let Some(p) = CELL.read() {
                        assert_eq!(p.b, p.a * 2, "torn read");
                    }
                }
            });
            writers.into_iter().flat_map(|w| w.join().unwrap()).collect::<Vec<_>>()
        });
        // None promises no commit. Every acknowledged update must have published a distinct,
        // consecutive value, and the quiescent cell must contain exactly those updates.
        commits.sort_unstable();
        let n = 8 * 5_000;
        assert_eq!(commits.len() as u64, n);
        assert!(commits.into_iter().eq(1..=n));
        assert_eq!(CELL.read(), Some(Pair { a: n, b: 2 * n, tag: 0 }));
    }

    #[test]
    fn bounded_update_can_lose_every_race_without_publishing_its_edit() {
        let cell = SnapCell::<u64, 1>::new(0);
        let mut wins = 0;
        let lost = cell.update(|copy| {
            *copy += 10_000;
            // Schedule a competing commit between this attempt's snapshot and its CAS.
            assert_eq!(cell.update(|live| *live += 1), Some(()));
            wins += 1;
        });
        assert_eq!(lost, None);
        assert_eq!(wins, UPDATE_TRIES);
        assert_eq!(cell.read(), Some(wins as u64));
        assert_eq!(cell.update(|v| *v += 1), Some(()));
        assert_eq!(cell.read(), Some(wins as u64 + 1));
    }

    #[test]
    fn a_stalled_updater_holds_nothing_the_others_need() {
        // One thread claims a slot and stops before publishing (as a thread
        // preempted mid-update would); every other update still completes.
        static CELL: SnapCell<u64, 1> = SnapCell::new(0);
        let stalled = (0..SLOTS)
            .find(|&slot| CELL.claimed[slot].compare_exchange(false, true, Ordering::Acquire, Ordering::Relaxed).is_ok())
            .unwrap();
        for _ in 0..100 {
            assert!(CELL.update(|v| *v += 1).is_some());
        }
        assert_eq!(CELL.read(), Some(100));
        CELL.claimed[stalled].store(false, Ordering::Release);
    }
}
