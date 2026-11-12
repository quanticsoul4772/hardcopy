//! `hardcopy doctor` (contracts/cli.md): every reason Hardcopy's hooks would not run, read from
//! the settings layers, policy registry values and the shells Claude Code uses.

use crate::settings::{self, InstallError};
use serde_json::Value;
use std::ffi::OsString;
use std::fmt::Write;
use std::path::{Path, PathBuf};

/// The managed settings folder on Windows (contracts/cli.md).
pub const MANAGED_DIR: &str = r"C:\Program Files\ClaudeCode";
/// Policy registry keys holding a `Settings` value.
pub const POLICY_KEYS: [(&str, &str); 2] = [
    ("HKLM policy", r"HKLM\SOFTWARE\Policies\ClaudeCode"),
    ("HKCU policy", r"HKCU\SOFTWARE\Policies\ClaudeCode"),
];

/// What doctor looks at. The binary fills it from the machine; tests fill it with temporary
/// paths.
#[derive(Debug)]
pub struct Inputs {
    /// The user settings file.
    pub user: PathBuf,
    /// The current folder, for `.claude\settings.json` and `.claude\settings.local.json`.
    pub project: PathBuf,
    pub managed_dir: PathBuf,
    /// Each policy source's name and its `Settings` value: absent, present or unreadable.
    pub policies: Vec<(String, Result<Option<String>, String>)>,
    /// This binary's path, as install writes it.
    pub exe: String,
    pub shells: Shells,
}

/// Shells found on the machine.
#[derive(Debug)]
pub struct Shells {
    pub git_bash: Option<PathBuf>,
    pub powershell5: Option<PathBuf>,
    pub pwsh7: Option<PathBuf>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Ok,
    Problem,
    Info,
}

/// Doctor's findings.
#[derive(Debug, Default)]
pub struct Report {
    pub lines: Vec<(Level, String)>,
    /// The hooks block is missing or not current and the user file can be edited.
    pub block_fixable: bool,
}

impl Report {
    fn add(&mut self, level: Level, text: impl Into<String>) {
        self.lines.push((level, text.into()));
    }

    #[must_use]
    pub fn has_problems(&self) -> bool {
        self.lines.iter().any(|(l, _)| *l == Level::Problem)
    }

    /// One line per finding, prefixed `problem:`, `ok:` or `info:`.
    #[must_use]
    pub fn text(&self) -> String {
        let mut out = String::new();
        for (level, line) in &self.lines {
            let tag = match level {
                Level::Ok => "ok",
                Level::Problem => "problem",
                Level::Info => "info",
            };
            let _ = writeln!(out, "{tag}: {line}");
        }
        out
    }
}

/// Checks every source in `inputs`. Changes nothing.
#[must_use]
pub fn check(inputs: &Inputs) -> Report {
    let mut r = Report::default();
    let user_shown = inputs.user.display().to_string();
    match read(&inputs.user) {
        Err(e) => r.add(Level::Problem, format!("cannot read {user_shown} ({e})")),
        Ok(text) => {
            let text = text.unwrap_or_default();
            if let Some(v) = parse(&mut r, &user_shown, &text) {
                layer_value(&mut r, &user_shown, &v, false);
                hooks_block(&mut r, &user_shown, &text, &v, &inputs.exe);
            }
        }
    }

    let claude = inputs.project.join(".claude");
    let user_key = crate::paths::normalize(&user_shown);
    for path in [
        claude.join("settings.json"),
        claude.join("settings.local.json"),
    ] {
        // Run from the profile folder, the project file is the user file already checked.
        if crate::paths::normalize(&path.display().to_string()) != user_key {
            layer(&mut r, &path, false);
        }
    }

    layer(
        &mut r,
        &inputs.managed_dir.join("managed-settings.json"),
        true,
    );
    let drop_in_dir = inputs.managed_dir.join("managed-settings.d");
    let mut drop_ins: Vec<PathBuf> = match std::fs::read_dir(&drop_in_dir) {
        Ok(entries) => entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("json"))
            })
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => {
            r.add(
                Level::Problem,
                format!("cannot read {} ({e})", drop_in_dir.display()),
            );
            Vec::new()
        }
    };
    drop_ins.sort();
    for path in drop_ins {
        layer(&mut r, &path, true);
    }

    for (name, value) in &inputs.policies {
        match value {
            Err(e) => r.add(
                Level::Problem,
                format!("cannot read the {name} Settings value ({e})"),
            ),
            Ok(Some(text)) => {
                if let Some(v) = parse(&mut r, &format!("the {name} Settings value"), text) {
                    layer_value(&mut r, name, &v, true);
                }
            }
            Ok(None) => {}
        }
    }

    shells(&mut r, &inputs.shells);
    r.add(
        Level::Info,
        "server-managed settings cannot be read locally; check /status in Claude Code",
    );
    r.add(
        Level::Info,
        "in Claude Code, the /hooks menu lists every configured hook with its source, and \
         claude --debug logs each hook run",
    );
    r
}

/// A settings layer other than the user file: problems only, no hooks block check.
fn layer(r: &mut Report, path: &Path, managed: bool) {
    let shown = path.display().to_string();
    match read(path) {
        Err(e) => r.add(Level::Problem, format!("cannot read {shown} ({e})")),
        Ok(None) => {}
        Ok(Some(text)) => {
            if let Some(v) = parse(r, &shown, &text) {
                layer_value(r, &shown, &v, managed);
            }
        }
    }
}

/// Reports on Hardcopy's hooks in the user settings. With the hardcopy plugin enabled, the hooks
/// come from the plugin, so a missing settings block is expected and a present one would run
/// every hook twice (feature 005 research R4).
fn hooks_block(r: &mut Report, shown: &str, text: &str, v: &Value, exe: &str) {
    let block = matches!(settings::uninstall_text(text), Ok(Some(_)));
    if plugin_enabled(v) {
        if block {
            r.add(
                Level::Problem,
                format!(
                    "Hardcopy's hooks are registered twice: by the settings block in {shown} and \
                     by the hardcopy plugin. Keep one: run hardcopy uninstall, or disable the \
                     plugin"
                ),
            );
        } else {
            r.add(
                Level::Ok,
                "Hardcopy's hooks come from the hardcopy plugin".to_string(),
            );
        }
        return;
    }
    match settings::install_text(text, exe) {
        Ok(None) => r.add(
            Level::Ok,
            format!("Hardcopy's hooks block is current in {shown}"),
        ),
        Ok(Some(_)) => {
            r.block_fixable = true;
            r.add(
                Level::Problem,
                format!(
                    "Hardcopy's hooks block is missing or not current in {shown}; run hardcopy \
                     install or hardcopy doctor --fix"
                ),
            );
        }
        // Reported by the parse above or the mixed-group scan.
        Err(InstallError::InvalidJson { .. } | InstallError::MixedGroup { .. }) => {}
        Err(e) => r.add(Level::Problem, format!("{shown} {e}")),
    }
}

/// Whether `enabledPlugins` turns on a plugin named `hardcopy` from any marketplace.
fn plugin_enabled(settings: &Value) -> bool {
    settings["enabledPlugins"].as_object().is_some_and(|m| {
        m.iter()
            .any(|(k, on)| k.starts_with("hardcopy@") && *on == true)
    })
}

/// The file's text, `None` when it does not exist.
fn read(path: &Path) -> std::io::Result<Option<String>> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(Some(t)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

fn parse(r: &mut Report, shown: &str, text: &str) -> Option<Value> {
    // A leading byte-order mark is valid, as install accepts it (spec FR-001).
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let text = if text.trim().is_empty() { "{}" } else { text };
    match serde_json::from_str(text) {
        Ok(v) => Some(v),
        Err(e) => {
            r.add(
                Level::Problem,
                format!(
                    "{shown} is not valid JSON at line {}, column {}",
                    e.line(),
                    e.column()
                ),
            );
            None
        }
    }
}

/// The hook switches and any mixed groups in one settings layer.
fn layer_value(r: &mut Report, source: &str, v: &Value, managed: bool) {
    switches(r, source, v, managed);
    for (event, index) in settings::mixed_groups(v) {
        r.add(
            Level::Problem,
            format!(
                "{source} has {event} hook group {} mixing Hardcopy with other commands",
                index + 1
            ),
        );
    }
}

fn switches(r: &mut Report, source: &str, v: &Value, managed: bool) {
    let note = if managed {
        "; this is managed and cannot be changed locally"
    } else {
        ""
    };
    if v["disableAllHooks"] == true {
        r.add(
            Level::Problem,
            format!("{source} sets disableAllHooks, so no hooks run{note}"),
        );
    }
    if v["allowManagedHooksOnly"] == true {
        r.add(
            Level::Problem,
            format!(
                "{source} sets allowManagedHooksOnly, so hooks outside managed settings do not \
                 run{note}"
            ),
        );
    }
}

fn shells(r: &mut Report, s: &Shells) {
    let found = |name: &str, p: Option<&PathBuf>| {
        p.map_or_else(
            || format!("{name} not found"),
            |p| format!("{name} found at {}", p.display()),
        )
    };
    r.add(Level::Info, found("Git Bash", s.git_bash.as_ref()));
    r.add(Level::Info, found("PowerShell 5.1", s.powershell5.as_ref()));
    r.add(Level::Info, found("PowerShell 7", s.pwsh7.as_ref()));
}

/// The value of `Settings` in `reg.exe query <key> /v Settings` output, if present.
#[must_use]
pub fn parse_reg_query(out: &str) -> Option<String> {
    out.lines().find_map(|line| {
        let after = line.trim_start().strip_prefix("Settings")?.trim_start();
        let (kind, value) = after.split_once(char::is_whitespace)?;
        kind.starts_with("REG_").then(|| value.trim().to_string())
    })
}

/// Git Bash in the order Claude Code looks: `CLAUDE_CODE_GIT_BASH_PATH`, the default install
/// path, then `bash.exe` on `PATH`.
#[must_use]
pub fn git_bash(
    env_path: Option<OsString>,
    exists: &dyn Fn(&Path) -> bool,
    path_var: Option<OsString>,
) -> Option<PathBuf> {
    if let Some(p) = env_path.filter(|p| !p.is_empty()).map(PathBuf::from)
        && exists(&p)
    {
        return Some(p);
    }
    let default = PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");
    if exists(&default) {
        return Some(default);
    }
    // The bash.exe in System32 is the WSL launcher, not Git Bash.
    let not_system32 = |p: &Path| {
        let dir = p.parent().map(|d| d.to_string_lossy().to_lowercase());
        !dir.is_some_and(|d| d.trim_end_matches('\\').ends_with(r"\windows\system32")) && exists(p)
    };
    on_path("bash.exe", path_var, &not_system32)
}

/// PowerShell 5.1 under `%SystemRoot%`.
#[must_use]
pub fn powershell5(
    system_root: Option<OsString>,
    exists: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let p = PathBuf::from(system_root?)
        .join("System32")
        .join("WindowsPowerShell")
        .join("v1.0")
        .join("powershell.exe");
    exists(&p).then_some(p)
}

/// The first `name` in the folders of `path_var`.
#[must_use]
pub fn on_path(
    name: &str,
    path_var: Option<OsString>,
    exists: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    std::env::split_paths(&path_var?)
        .map(|d| d.join(name))
        .find(|p| exists(p))
}

/// Doctor's inputs from this machine.
///
/// # Errors
/// Fails when the current folder cannot be read.
pub fn machine_inputs(user: PathBuf, exe: String) -> std::io::Result<Inputs> {
    let exists = |p: &Path| p.is_file();
    let policies = POLICY_KEYS
        .iter()
        .map(|(name, key)| ((*name).to_string(), reg_settings(key)))
        .collect();
    Ok(Inputs {
        user,
        project: std::env::current_dir()?,
        managed_dir: PathBuf::from(MANAGED_DIR),
        policies,
        exe,
        shells: Shells {
            git_bash: git_bash(
                std::env::var_os("CLAUDE_CODE_GIT_BASH_PATH"),
                &exists,
                std::env::var_os("PATH"),
            ),
            powershell5: powershell5(std::env::var_os("SystemRoot"), &exists),
            pwsh7: on_path("pwsh.exe", std::env::var_os("PATH"), &exists),
        },
    })
}

/// The `Settings` value under a policy key: `Ok(None)` when absent, `Err` when it cannot be
/// read.
fn reg_settings(key: &str) -> Result<Option<String>, String> {
    let out = std::process::Command::new("reg.exe")
        .args(["query", key, "/v", "Settings"])
        .output()
        .map_err(|e| format!("cannot run reg.exe: {e}"))?;
    if out.status.success() {
        return Ok(parse_reg_query(&String::from_utf8_lossy(&out.stdout)));
    }
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    if err.contains("unable to find") {
        Ok(None)
    } else {
        Err(err)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Recorded from `reg.exe query` on Windows 11 (a Run key, renamed to the policy layout).
    const PRESENT: &str = "\r\nHKEY_LOCAL_MACHINE\\SOFTWARE\\Policies\\ClaudeCode\r\n    Settings    REG_SZ    {\"disableAllHooks\": true}\r\n\r\n";
    const ABSENT: &str =
        "ERROR: The system was unable to find the specified registry key or value.\r\n";

    #[test]
    fn parses_the_settings_value() {
        assert_eq!(
            parse_reg_query(PRESENT).as_deref(),
            Some(r#"{"disableAllHooks": true}"#)
        );
        assert_eq!(parse_reg_query(ABSENT), None);
        assert_eq!(parse_reg_query(""), None);
    }

    #[test]
    fn git_bash_follows_the_documented_order() {
        let all = |_: &Path| true;
        let none = |_: &Path| false;
        let env = Some(OsString::from(r"D:\tools\bash.exe"));
        let path = Some(OsString::from(r"D:\bin;E:\other"));
        assert_eq!(
            git_bash(env.clone(), &all, path.clone()),
            Some(PathBuf::from(r"D:\tools\bash.exe"))
        );
        let no_env_file = |p: &Path| p != Path::new(r"D:\tools\bash.exe");
        assert_eq!(
            git_bash(env, &no_env_file, path.clone()),
            Some(PathBuf::from(r"C:\Program Files\Git\bin\bash.exe"))
        );
        let only_path = |p: &Path| p == Path::new(r"E:\other\bash.exe");
        assert_eq!(
            git_bash(None, &only_path, path),
            Some(PathBuf::from(r"E:\other\bash.exe"))
        );
        assert_eq!(git_bash(None, &none, None), None);
    }

    #[test]
    fn the_wsl_launcher_in_system32_is_not_git_bash() {
        let wsl = |p: &Path| {
            p == Path::new(r"C:\Windows\system32\bash.exe")
                || p == Path::new(r"E:\git\bin\bash.exe")
        };
        let only_wsl = Some(OsString::from(r"C:\Windows\system32;D:\bin"));
        assert_eq!(git_bash(None, &wsl, only_wsl), None);
        let both = Some(OsString::from(r"C:\WINDOWS\System32;E:\git\bin"));
        assert_eq!(
            git_bash(None, &wsl, both),
            Some(PathBuf::from(r"E:\git\bin\bash.exe"))
        );
    }

    #[test]
    fn powershell_paths() {
        let all = |_: &Path| true;
        assert_eq!(
            powershell5(Some(OsString::from(r"C:\Windows")), &all),
            Some(PathBuf::from(
                r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"
            ))
        );
        assert_eq!(
            on_path("pwsh.exe", Some(OsString::from(r"C:\ps7")), &all),
            Some(PathBuf::from(r"C:\ps7\pwsh.exe"))
        );
    }
}
