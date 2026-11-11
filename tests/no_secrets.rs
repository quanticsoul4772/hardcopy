//! Guard: no committed source, test or fixture file may hold a string Hardcopy's own redactor
//! would treat as a secret. Synthetic samples must be split (`~~` in fixture files, `concat!` in
//! code) so secret scanners never see a whole one.

use hardcopy::redact::redact;
use std::path::{Path, PathBuf};

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            files(&path, out);
        } else {
            out.push(path);
        }
    }
}

#[test]
fn committed_files_hold_no_secret_shaped_strings() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut all = Vec::new();
    for dir in ["src", "tests", "tools/fixtures/src"] {
        files(&root.join(dir), &mut all);
    }
    assert!(all.len() > 10, "scan found too few files: {}", all.len());

    let mut hits = Vec::new();
    for path in &all {
        let Ok(text) = std::fs::read_to_string(path) else {
            continue; // not UTF-8 text
        };
        for (n, line) in text.lines().enumerate() {
            let out = redact(line);
            if out.count > 0 {
                hits.push(format!("{}:{}: {}", path.display(), n + 1, out.text));
            }
        }
    }
    assert!(
        hits.is_empty(),
        "secret-shaped strings found:\n{}",
        hits.join("\n")
    );
}
