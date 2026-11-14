//! A stand-in for the `claude` command, used only by the driver test
//! (`tests/driver.rs`): `--version`, the `plugin` commands arm B runs, and the stream-json session
//! the driver feeds one prompt at a time. Each turn's result is the prompt itself, so the test can
//! see which prompt went where; `/compact` also writes a compaction boundary and summary. The
//! init event carries the arguments the stub received, so the test can check them. With
//! `HC_STUB_LINGER` set to a file path, the stub writes its process id there, answers the first
//! turn with an error result, and stays alive after its stdin closes, as Claude Code's node process
//! can outlive the `claude.cmd` shim the driver starts.

use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::process::ExitCode;

/// Runs the stub with the arguments the driver passes to `claude`.
pub fn run(args: &[&str]) -> ExitCode {
    match args.first() {
        Some(&"--version") => {
            println!("0.0.0 (stub)");
            ExitCode::SUCCESS
        }
        Some(&"plugin") => ExitCode::SUCCESS,
        _ => match session(args) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("stub-claude: {e}");
                ExitCode::FAILURE
            }
        },
    }
}

fn session(args: &[&str]) -> std::io::Result<()> {
    let linger = std::env::var_os("HC_STUB_LINGER");
    if let Some(path) = &linger {
        std::fs::write(path, std::process::id().to_string())?;
    }
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    let mut first = true;
    for line in stdin.lock().lines() {
        let line = line?;
        let Ok(message) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let prompt = message["message"]["content"].as_str().unwrap_or_default();
        let mut events = Vec::new();
        if first {
            events.push(
                json!({"type": "system", "subtype": "init", "model": "stub-model", "args": args}),
            );
            first = false;
        }
        if prompt == "/compact" {
            events.push(json!({"type": "system", "subtype": "compact_boundary",
                "compact_metadata": {"trigger": "manual", "pre_tokens": 1000, "post_tokens": 100}}));
            events.push(json!({"type": "user", "isSynthetic": true,
                "message": {"role": "user", "content": "stub summary"}}));
        } else {
            events.push(json!({"type": "assistant",
                "message": {"content": [{"type": "text", "text": prompt}]}}));
        }
        events.push(
            json!({"type": "result", "subtype": "success", "is_error": linger.is_some(),
            "result": prompt, "total_cost_usd": 0.0}),
        );
        for event in events {
            writeln!(out, "{event}")?;
        }
        out.flush()?;
    }
    if linger.is_some() {
        std::thread::sleep(std::time::Duration::from_mins(2));
    }
    Ok(())
}
