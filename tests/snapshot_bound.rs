//! Exercise the real public constructor without ever reading uninitialized bytes.
use std::io::Write;
use std::process::{Command, Stdio};

#[test]
fn padded_copy_needs_an_explicit_snapshot_encoding() {
    let module = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/hook_lock.rs");
    let source = format!(
        r#"
        #[path = {module:?}] mod hook_lock;
        #[derive(Clone, Copy)] #[repr(C)] struct Padded(u8, u32);
        fn main() {{ let _ = hook_lock::SnapCell::<Padded, 1>::new(Padded(1, 2)); }}
    "#
    );
    let mut rustc = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .args(["--edition=2021", "--emit=metadata", "-o", "-", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    rustc
        .stdin
        .take()
        .unwrap()
        .write_all(source.as_bytes())
        .unwrap();
    let result = rustc.wait_with_output().unwrap();
    assert!(
        !result.status.success(),
        "SnapCell accepted a padded Copy without an encoding"
    );
    let diagnostic = String::from_utf8_lossy(&result.stderr);
    assert!(
        diagnostic.contains("Padded: Snap") && diagnostic.contains("E0277"),
        "{diagnostic}"
    );
}
