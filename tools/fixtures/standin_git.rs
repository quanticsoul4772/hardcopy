//! A stand-in for `git` in tests (feature 007, T006), compiled by the tests with `rustc` into a
//! test folder; never part of the package. It ignores its arguments, writes `STANDIN_OUT` to
//! stdout with each `\0` (backslash, zero) turned into a NUL byte, writes a marker file when
//! `STANDIN_MARKER` names one, and exits with `STANDIN_CODE` (0 when unset). With
//! `STANDIN_SLEEP_MS` set it first waits that many milliseconds.

use std::io::Write;

fn main() {
    if let Some(ms) = std::env::var("STANDIN_SLEEP_MS")
        .ok()
        .and_then(|m| m.parse().ok())
    {
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
    if let Some(marker) = std::env::var_os("STANDIN_MARKER") {
        let _ = std::fs::write(marker, "");
    }
    let out = std::env::var("STANDIN_OUT").unwrap_or_default();
    let _ = std::io::stdout().write_all(out.replace("\\0", "\0").as_bytes());
    let code = std::env::var("STANDIN_CODE")
        .ok()
        .and_then(|c| c.parse().ok())
        .unwrap_or(0);
    std::process::exit(code);
}
