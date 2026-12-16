//! Process-lifetime failure latch for a diagnostic output.

use std::{
    io,
    sync::atomic::{AtomicBool, Ordering},
};

pub(crate) struct FailureLatch(AtomicBool);

impl FailureLatch {
    pub(crate) const fn new() -> Self {
        Self(AtomicBool::new(false))
    }

    pub(crate) fn failed(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    pub(crate) fn attempt<T>(
        &self,
        enabled: bool,
        operation: impl FnOnce() -> io::Result<T>,
        report: impl FnOnce(&io::Error),
    ) -> Option<io::Result<T>> {
        if !enabled || self.failed() {
            return None;
        }
        let result = operation();
        if let Err(error) = &result {
            if !self.0.swap(true, Ordering::AcqRel) {
                report(error);
            }
        }
        Some(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn failed_sink_reports_once_and_skips_later_writes() {
        let sink = FailureLatch::new();
        let calls = Cell::new(0);
        let reports = Cell::new(0);
        let write = || {
            calls.set(calls.get() + 1);
            Err::<(), _>(io::Error::other("injected write failure"))
        };
        let report = |error: &io::Error| {
            assert_eq!(error.to_string(), "injected write failure");
            reports.set(reports.get() + 1);
        };
        assert!(sink.attempt(false, write, report).is_none());
        assert!(!sink.failed());
        assert!(matches!(sink.attempt(true, write, report), Some(Err(_))));
        assert!(sink.attempt(true, write, report).is_none());
        assert_eq!((calls.get(), reports.get()), (1, 1));
        assert!(matches!(
            FailureLatch::new().attempt(true, || Ok(7), report),
            Some(Ok(7))
        ));
    }
}
