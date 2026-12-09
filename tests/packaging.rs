//! Feature 005: the plugin templates and the packaging script.

mod common;

use serde_json::Value;
use std::path::{Path, PathBuf};

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn json(path: &Path) -> Value {
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

const PLUGIN: &str = "packaging/marketplace/plugins/hardcopy";

// T005
#[test]
fn plugin_hooks_match_the_settings_install_exactly() {
    let hooks = json(&root().join(PLUGIN).join("hooks/hooks.json"));
    let events = hooks["hooks"].as_object().expect("hooks object");
    let mut names: Vec<&str> = Vec::new();
    for (event, ..) in hardcopy::settings::EVENTS {
        if !names.contains(&event) {
            names.push(event);
        }
    }
    assert_eq!(events.len(), names.len(), "{hooks}");
    for event in names {
        let expected: Vec<(Option<&str>, &str, u32)> = hardcopy::settings::EVENTS
            .iter()
            .filter(|(e, ..)| *e == event)
            .map(|&(_, matcher, sub, timeout)| (matcher, sub, timeout))
            .collect();
        let groups = events[event]
            .as_array()
            .unwrap_or_else(|| panic!("{event} missing"));
        assert_eq!(groups.len(), expected.len(), "{event}");
        for (group, (matcher, sub, timeout)) in groups.iter().zip(expected) {
            assert_eq!(
                group.get("matcher").and_then(Value::as_str),
                matcher,
                "{event}"
            );
            let list = group["hooks"].as_array().expect("hooks");
            assert_eq!(list.len(), 1, "{event}");
            let h = &list[0];
            assert_eq!(h["type"], "command", "{event}");
            assert_eq!(
                h["command"], "${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe",
                "{event}"
            );
            assert_eq!(h["args"], serde_json::json!([sub]), "{event}");
            assert_eq!(h["timeout"], timeout, "{event}");
            assert!(h.get("shell").is_none(), "{event}: exec form has no shell");
        }
    }
}

#[test]
fn plugin_metadata_names_and_disclaims() {
    let manifest = json(&root().join(PLUGIN).join(".claude-plugin/plugin.json"));
    assert_eq!(manifest["name"], "hardcopy");
    assert_eq!(manifest["displayName"], "Hardcopy for Claude Code");
    assert!(
        manifest["description"]
            .as_str()
            .is_some_and(|d| d.ends_with("Not affiliated with or endorsed by Anthropic.")),
        "{manifest}"
    );
    let market = json(&root().join("packaging/marketplace/.claude-plugin/marketplace.json"));
    // US4 scenario 3: both plugin descriptions use the wording "Hardcopy for Claude Code".
    for description in [
        &manifest["description"],
        &market["plugins"][0]["description"],
    ] {
        assert!(
            description
                .as_str()
                .is_some_and(|d| d.starts_with("Hardcopy for Claude Code:")),
            "{description}"
        );
    }
    assert_eq!(market["plugins"][0]["name"], "hardcopy");
    assert_eq!(market["plugins"][0]["source"], "./plugins/hardcopy");
    assert!(
        !root().join(PLUGIN).join("bin").exists(),
        "no top-level bin/"
    );
    for skill in ["now", "handoff"] {
        let text =
            std::fs::read_to_string(root().join(PLUGIN).join(format!("skills/{skill}/SKILL.md")))
                .expect("skill");
        assert!(
            text.contains(&format!(
                "${{CLAUDE_PLUGIN_ROOT}}/scripts/hardcopy.exe\" {skill}"
            )),
            "{skill}: {text}"
        );
    }
}

/// The codes of `claude plugin validate`'s warnings: each warning line starts with "❯" and
/// names its code in parentheses, as in "(`ICON_MISSING`)".
fn warning_codes(text: &str) -> Vec<String> {
    text.lines()
        .filter(|l| l.trim_start().starts_with('❯'))
        .filter_map(|l| {
            l.split('(').skip(1).find_map(|rest| {
                let code = rest.split(')').next()?;
                (!code.is_empty() && code.chars().all(|c| c.is_ascii_uppercase() || c == '_'))
                    .then(|| code.to_string())
            })
        })
        .collect()
}

fn temp() -> PathBuf {
    common::sweep_old_sandboxes();
    let dir = std::env::temp_dir().join(format!(
        "hardcopy-pkg-it-{}-{}",
        std::process::id(),
        common::started()
    ));
    common::mark(&dir);
    // Windows reuses process ids: start from an empty folder.
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// The Windows PowerShell to run the script with: pwsh when present, else powershell.
fn shell() -> &'static str {
    let found = |s: &str| {
        std::process::Command::new(s)
            .args(["-NoProfile", "-Command", "exit 0"])
            .status()
            .is_ok_and(|st| st.success())
    };
    if found("pwsh") {
        "pwsh"
    } else {
        assert!(
            found("powershell"),
            "neither pwsh nor powershell is available"
        );
        "powershell"
    }
}

// T010
#[test]
fn package_script_renders_the_zip_marketplace_and_scoop_manifest() {
    let out = temp();
    let run = std::process::Command::new(shell())
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(root().join("scripts/package.ps1"))
        .args([
            "-Exe",
            env!("CARGO_BIN_EXE_hardcopy"),
            "-Version",
            "9.8.7",
            "-ZipUrl",
            "http://localhost:1/z.zip",
            "-Out",
        ])
        .arg(&out)
        .output()
        .expect("run package.ps1");
    let stdout = String::from_utf8_lossy(&run.stdout);
    assert!(
        run.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&run.stderr)
    );
    let zip = "hardcopy-9.8.7-x86_64-pc-windows-msvc.zip";
    let line = stdout.lines().last().expect("hash line");
    let (sha, name) = line.split_once("  ").expect("<sha>  <name>");
    assert_eq!(name, zip);
    assert_eq!(sha.len(), 64, "{line}");

    let listing = std::process::Command::new("tar")
        .arg("-tf")
        .arg(out.join(zip))
        .output()
        .expect("tar");
    let files = String::from_utf8_lossy(&listing.stdout);
    for f in [
        "hardcopy.exe",
        "README.md",
        "LICENSE",
        "THIRD_PARTY_NOTICES.md",
    ] {
        assert!(files.lines().any(|l| l == f), "{f} missing: {files}");
    }

    let plugin = out.join("marketplace/plugins/hardcopy");
    assert_eq!(
        json(&plugin.join(".claude-plugin/plugin.json"))["version"],
        "9.8.7"
    );
    assert!(plugin.join("scripts/hardcopy.exe").is_file());
    assert!(!plugin.join("bin").exists());
    let bucket = json(&out.join("bucket/hardcopy.json"));
    assert_eq!(bucket["version"], "9.8.7");
    assert_eq!(bucket["architecture"]["64bit"]["hash"], sha);
    assert_eq!(
        bucket["architecture"]["64bit"]["url"],
        "http://localhost:1/z.zip"
    );

    // Validation needs the Claude Code CLI; CI's gate job has none, the owner's machine does.
    match std::process::Command::new("claude")
        .args(["plugin", "validate"])
        .arg(&plugin)
        .output()
    {
        Ok(v) => {
            let text = String::from_utf8_lossy(&v.stdout).to_string()
                + &String::from_utf8_lossy(&v.stderr);
            assert!(
                text.contains("✔ Validation passed") && !text.contains("passed with warnings"),
                "{text}"
            );
            // Only the icon warning is allowed: FR-011 rules out images (SC-003, spec audit).
            let others: Vec<String> = warning_codes(&text)
                .into_iter()
                .filter(|c| c != "ICON_MISSING")
                .collect();
            assert!(others.is_empty(), "unexpected warnings {others:?}: {text}");
        }
        Err(e) => eprintln!("claude not on PATH ({e}); plugin validation skipped"),
    }
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn warning_codes_lists_every_validator_warning_code() {
    let text = "  ❯ .claude-plugin/plugin.json icon: No icon (ICON_MISSING). No icon found.\n  \
                ❯ README.md: too short (README_SHORT).\n  ❯ The repository root was taken to be X.\n";
    assert_eq!(warning_codes(text), ["ICON_MISSING", "README_SHORT"]);
}

/// Spec 005 audit: each skill's command works in bash and PowerShell (the call operator `&`
/// before the quoted path), and the handoff phase travels in `HARDCOPY_PHASE`, never as an
/// argument.
#[test]
fn the_skills_give_bash_and_powershell_forms_and_pass_the_phase_in_the_environment() {
    for skill in ["now", "handoff"] {
        let text =
            std::fs::read_to_string(root().join(PLUGIN).join(format!("skills/{skill}/SKILL.md")))
                .expect("skill");
        let path = "\"${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe\"";
        assert!(text.contains("Bash"), "{skill}: {text}");
        assert!(text.contains("PowerShell"), "{skill}: {text}");
        assert!(
            text.contains(&format!("& {path} {skill}")),
            "{skill}: {text}"
        );
    }
    // The phase travels in HARDCOPY_PHASE, set in single quotes: Windows PowerShell 5.1 drops
    // double quotes inside native arguments.
    let handoff = std::fs::read_to_string(root().join(PLUGIN).join("skills/handoff/SKILL.md"))
        .expect("skill");
    assert!(!handoff.contains("\"$ARGUMENTS\""), "{handoff}");
    // Git Bash would rewrite a phase starting with `/` as a Windows path.
    assert!(
        handoff.contains("MSYS2_ENV_CONV_EXCL=HARDCOPY_PHASE HARDCOPY_PHASE="),
        "{handoff}"
    );
    assert!(handoff.contains("HARDCOPY_PHASE='<phase>' \"${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe\" handoff --phase-from-env"), "{handoff}");
    assert!(
        handoff.contains("$env:HARDCOPY_PHASE = '<phase>'"),
        "{handoff}"
    );
    assert!(
        handoff
            .contains("& \"${CLAUDE_PLUGIN_ROOT}/scripts/hardcopy.exe\" handoff --phase-from-env"),
        "{handoff}"
    );
    assert!(
        handoff.contains("'\\''") && handoff.contains("`''`"),
        "{handoff}"
    );
    assert!(
        handoff.contains('\u{2019}'),
        "curly quotes named: {handoff}"
    );
}

#[test]
fn the_scoop_note_says_install_only_without_the_plugin() {
    let manifest = json(&root().join("packaging/scoop/hardcopy.json"));
    let notes = manifest["notes"].as_str().expect("notes");
    assert!(notes.contains("hardcopy install"), "{notes}");
    assert!(notes.contains("plugin"), "{notes}");
}
