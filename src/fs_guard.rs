//! Disable nn::fs auto-abort only around a Deluxe filesystem operation.

#[cfg(target_os = "switch")]
mod switch {
    use std::{ffi::c_void, mem::MaybeUninit};

    extern "C" {
        #[link_name = "_ZN2nn2fs23ScopedAutoAbortDisablerC1Ev"]
        fn disabler_init(this: *mut *const c_void);
        #[link_name = "_ZN2nn2fs25SetCurrentThreadFsContextEPKNS0_9FsContextE"]
        fn restore_context(context: *const c_void);
    }

    // In Smash 13.0.5 the SDK constructor saves its previous FsContext in
    // the one pointer-sized field of this object, then installs the
    // all-return policy in the current thread's TLS. The destructor is
    // inlined in the SDK, so restore via the exported TLS setter.
    pub(super) struct Restore(*const c_void);

    impl Restore {
        pub(super) fn enter() -> Self {
            let mut previous = MaybeUninit::uninit();
            // SAFETY: the 13.0.5 constructor initializes exactly one context
            // pointer through its `this` argument.
            unsafe {
                disabler_init(previous.as_mut_ptr());
                Self(previous.assume_init())
            }
        }
    }

    impl Drop for Restore {
        fn drop(&mut self) {
            // SAFETY: this is the saved SDK context on the same thread.
            unsafe { restore_context(self.0) };
        }
    }
}

/// Run a synchronous, Deluxe-owned FS operation. Callbacks into the game and
/// other plugins must be outside this scope.
pub(crate) fn with<T>(operation: impl FnOnce() -> T) -> T {
    #[cfg(target_os = "switch")]
    let _restore = switch::Restore::enter();
    operation()
}
