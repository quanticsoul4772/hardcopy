//! Published measurement runs keep their recorded bytes on every checkout, so recomputing a score
//! from them (SC-002) compares the same bytes the run did.

use std::path::Path;
use std::process::Command;

#[test]
fn published_runs_are_stored_without_line_ending_conversion() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let out = Command::new("git")
        .arg("-C")
        .arg(&repo)
        .args([
            "check-attr",
            "text",
            "--",
            "docs/measurement/2026-11-13/README.md",
        ])
        .output()
        .expect("git check-attr");
    let line = String::from_utf8_lossy(&out.stdout);
    assert!(line.trim_end().ends_with("text: unset"), "{line}");
}
