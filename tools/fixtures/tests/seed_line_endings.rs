//! The measurement seed is checked out with LF line endings on every machine, so a run and its
//! scoring compare the same bytes in the `unchanged` check (006 plan step 1).

use std::path::{Path, PathBuf};

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            // Python's byte-code cache is not part of the seed.
            if path.file_name().is_some_and(|n| n != "__pycache__") {
                files(&path, out);
            }
        } else {
            out.push(path);
        }
    }
}

#[test]
fn no_seed_file_holds_a_carriage_return() {
    let seed = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/measurement/scenario/seed");
    let mut all = Vec::new();
    files(&seed, &mut all);
    assert!(!all.is_empty(), "no seed files under {}", seed.display());
    let with_cr: Vec<String> = all
        .iter()
        .filter(|p| std::fs::read(p).is_ok_and(|b| b.contains(&b'\r')))
        .map(|p| p.display().to_string())
        .collect();
    assert!(
        with_cr.is_empty(),
        "seed files with CR bytes:\n{}",
        with_cr.join("\n")
    );
}
