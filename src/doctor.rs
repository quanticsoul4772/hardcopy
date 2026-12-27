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
    /// Claude Code's record of installed plugins, `plugins\installed_plugins.json`.
    pub installed_plugins: PathBuf,
    pub shells: Shells,
    /// The first git in the folders of `PATH`, which recording shell edits runs (feature 007).
    pub git: Option<GitProbe>,
}

/// A git program found on `PATH` and what its `--version` printed.
#[derive(Debug, Clone)]
pub struct GitProbe {
    pub path: PathBuf,
    /// Its `--version` output; `None` when it did not run, did not succeed or timed out.
    pub output: Option<String>,
    /// It did not end within the time limit and was stopped.
    pub timed_out: bool,
}

/// How long doctor waits for `git --version`.
const GIT_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(5);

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

    /// The exit code: 3 with a problem, 0 without one (contracts/cli.md).
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        if self.has_problems() { 3 } else { 0 }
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
    let managed = Managed::read(inputs);
    // Whether the shell hooks, which need git, are registered (feature 007).
    let mut shell_registered = managed
        .hooks
        .iter()
        .any(|(_, v)| shell_hooks_in_settings(v));
    match read(&inputs.user) {
        Err(e) => r.add(Level::Problem, format!("cannot read {user_shown} ({e})")),
        Ok(text) => {
            let text = text.unwrap_or_default();
            if let Some(v) = parse(&mut r, &user_shown, &text) {
                shape(&mut r, &user_shown, &text);
                layer_value(&mut r, &user_shown, &v, false, &managed);
                let plugin = plugin_present(&mut r, &v, &inputs.installed_plugins);
                if managed.hooks.is_empty() {
                    let exe = &inputs.exe;
                    hooks_block(&mut r, &user_shown, &text, &v, plugin, exe, managed.only);
                } else {
                    beside_managed(&mut r, &user_shown, &v, plugin, managed.only);
                }
                shell_registered |= shell_hooks_in_settings(&v)
                    || plugin_folders(&v, &inputs.installed_plugins)
                        .iter()
                        .any(|d| shell_hooks_in_plugin(d));
            }
        }
    }

    managed_hooks(&mut r, &managed);

    let claude = inputs.project.join(".claude");
    let user_key = crate::paths::normalize(&user_shown);
    for path in [
        claude.join("settings.json"),
        claude.join("settings.local.json"),
    ] {
        // Run from the profile folder, the project file is the user file already checked.
        if crate::paths::normalize(&path.display().to_string()) != user_key {
            layer(&mut r, &path, false, &managed);
        }
    }

    layer(
        &mut r,
        &inputs.managed_dir.join("managed-settings.json"),
        true,
        &managed,
    );
    match drop_ins(&inputs.managed_dir) {
        Ok(paths) => {
            for path in paths {
                layer(&mut r, &path, true, &managed);
            }
        }
        Err(e) => r.add(
            Level::Problem,
            format!(
                "cannot read {} ({e})",
                inputs.managed_dir.join("managed-settings.d").display()
            ),
        ),
    }

    for (name, value) in &inputs.policies {
        match value {
            Err(e) => r.add(
                Level::Problem,
                format!("cannot read the {name} Settings value ({e})"),
            ),
            Ok(Some(text)) => {
                let shown = format!("the {name} Settings value");
                if let Some(v) = parse(&mut r, &shown, text) {
                    shape(&mut r, &shown, text);
                    layer_value(&mut r, name, &v, true, &managed);
                }
            }
            Ok(None) => {}
        }
    }

    let (level, line) = git_line(inputs.git.as_ref(), shell_registered);
    r.add(level, line);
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

/// The drop-in files of the managed settings folder, in the order Claude Code reads them; none
/// when the folder does not exist.
fn drop_ins(managed_dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut paths: Vec<PathBuf> = match std::fs::read_dir(managed_dir.join("managed-settings.d")) {
        Ok(entries) => entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| {
                p.extension()
                    .is_some_and(|x| x.eq_ignore_ascii_case("json"))
            })
            .collect(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e),
    };
    paths.sort();
    Ok(paths)
}

/// What the managed layers (file, drop-ins and policy values) say about Hardcopy.
#[derive(Default)]
struct Managed {
    /// Each managed layer that runs a Hardcopy command: its name and value.
    hooks: Vec<(String, Value)>,
    /// A managed layer sets `allowManagedHooksOnly`.
    only: bool,
}

impl Managed {
    /// Reads the managed layers. One that cannot be read or parsed is skipped here; [`check`]
    /// reports it.
    fn read(inputs: &Inputs) -> Self {
        let mut paths = vec![inputs.managed_dir.join("managed-settings.json")];
        paths.extend(drop_ins(&inputs.managed_dir).unwrap_or_default());
        let files = paths.into_iter().filter_map(|p| {
            let text = read(&p).ok().flatten()?;
            Some((p.display().to_string(), text))
        });
        let policies = inputs.policies.iter().filter_map(|(name, value)| {
            let text = value.as_ref().ok()?.clone()?;
            Some((format!("the {name} Settings value"), text))
        });
        let mut managed = Self::default();
        for (name, text) in files.chain(policies) {
            let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
            let Ok(v) = serde_json::from_str::<Value>(text) else {
                continue;
            };
            managed.only |= v["allowManagedHooksOnly"] == true;
            if settings::has_hardcopy_hook(&v) {
                managed.hooks.push((name, v));
            }
        }
        managed
    }
}

/// Reports on Hardcopy's hooks in managed settings: whether they are all there. Install writes
/// only the user file, so what is missing has to be added where the others are.
fn managed_hooks(r: &mut Report, managed: &Managed) {
    if managed.hooks.is_empty() {
        return;
    }
    let names: Vec<&str> = managed.hooks.iter().map(|(n, _)| n.as_str()).collect();
    let names = names.join(" and ");
    let values: Vec<&Value> = managed.hooks.iter().map(|(_, v)| v).collect();
    let missing = settings::missing_hooks(&values);
    if missing.is_empty() {
        r.add(
            Level::Ok,
            format!("Hardcopy's hooks come from managed settings, {names}"),
        );
    } else {
        r.add(
            Level::Problem,
            format!(
                "Hardcopy's hooks in managed settings, {names}, are incomplete. Missing: {}. They \
                 must be added there; hardcopy install changes only the user settings",
                missing.join(", ")
            ),
        );
    }
}

/// Reports on a hooks block or plugin in the user settings when managed settings already run
/// Hardcopy: with `only` they do not run, otherwise every hook runs twice.
fn beside_managed(r: &mut Report, shown: &str, v: &Value, plugin: Plugin, only: bool) {
    let source = if settings::has_hardcopy_hook(v) {
        format!("the settings block in {shown}")
    } else if plugin == Plugin::Present {
        format!("the hardcopy plugin, enabled in {shown}")
    } else {
        return;
    };
    if only {
        r.add(
            Level::Info,
            format!(
                "the hooks from {source} do not run, because only managed hooks run; the ones in \
                 managed settings do"
            ),
        );
    } else {
        r.add(
            Level::Problem,
            format!(
                "Hardcopy's hooks are registered twice: by {source} and by managed settings. \
                 Remove the first"
            ),
        );
    }
}

/// A settings layer other than the user file: problems only, no hooks block check.
fn layer(r: &mut Report, path: &Path, is_managed: bool, managed: &Managed) {
    let shown = path.display().to_string();
    match read(path) {
        Err(e) => r.add(Level::Problem, format!("cannot read {shown} ({e})")),
        Ok(None) => {}
        Ok(Some(text)) => {
            if let Some(v) = parse(r, &shown, &text) {
                shape(r, &shown, &text);
                layer_value(r, &shown, &v, is_managed, managed);
            }
        }
    }
}

/// A settings file Claude Code may misread: a duplicate key, a non-object root or `hooks`, or a
/// non-array event, in any layer (spec FR-013, analyze 2026-11-12).
fn shape(r: &mut Report, shown: &str, text: &str) {
    if let Err(e) = settings::shape(text) {
        r.add(Level::Problem, format!("{shown} {e}"));
    }
}

/// Reports on Hardcopy's hooks in the user settings. With the hardcopy plugin present (enabled
/// and installed), the hooks come from the plugin, so a missing settings block is expected and a
/// present one would run every hook twice (feature 005 research R4). With the plugin's state
/// unknown, the block is not judged. With `only`, managed settings let only their own hooks run
/// and hold none of Hardcopy's, so install is not offered: its block would not run.
fn hooks_block(
    r: &mut Report,
    shown: &str,
    text: &str,
    v: &Value,
    plugin: Plugin,
    exe: &str,
    only: bool,
) {
    // Any group running a Hardcopy command, mixed groups included: those still run (analyze
    // 2026-11-12).
    let block = settings::has_hardcopy_hook(v);
    if plugin == Plugin::Unknown {
        // Offering install here could register the hooks twice (spec 005 audit).
        r.add(
            Level::Problem,
            format!(
                "Hardcopy's hooks block in {shown} was not checked: the hardcopy plugin is \
                 enabled but Claude Code's plugin record could not be read. Check the record \
                 first"
            ),
        );
        return;
    }
    if plugin == Plugin::Present {
        if block {
            // Uninstall refuses a mixed group, so then the fix is by hand (analyze 2026-11-12).
            let fix = if settings::mixed_groups(v).is_empty() {
                "run hardcopy uninstall, or disable the plugin"
            } else {
                "remove Hardcopy from the mixed group by hand, or disable the plugin"
            };
            r.add(
                Level::Problem,
                format!(
                    "Hardcopy's hooks are registered twice: by the settings block in {shown} and \
                     by the hardcopy plugin. Keep one: {fix}"
                ),
            );
        } else {
            r.add(
                Level::Ok,
                format!("Hardcopy's hooks come from the hardcopy plugin, enabled in {shown}"),
            );
        }
        return;
    }
    // A leading byte-order mark is valid, as install accepts it (spec FR-001).
    match settings::install_text(text.strip_prefix('\u{feff}').unwrap_or(text), exe) {
        Ok(None) => r.add(
            Level::Ok,
            format!("Hardcopy's hooks block is current in {shown}"),
        ),
        Ok(Some(_)) if only => r.add(
            Level::Problem,
            "Hardcopy's hooks must be added to managed settings to run; a block that hardcopy \
             install writes would not",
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
        // Reported by the parse, the shape check or the mixed-group scan.
        Err(
            InstallError::InvalidJson { .. }
            | InstallError::MixedGroup { .. }
            | InstallError::NotAnObject(_)
            | InstallError::NotAnArray(_)
            | InstallError::DuplicateKey(_),
        ) => {}
        Err(e) => r.add(Level::Problem, format!("{shown} {e}")),
    }
}

/// Whether the hardcopy plugin supplies the hooks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Plugin {
    /// Enabled and recorded as installed.
    Present,
    /// Not enabled, or enabled but not recorded as installed (a leftover entry).
    Absent,
    /// Enabled, but Claude Code's plugin record cannot be read.
    Unknown,
}

/// Whether a plugin named `hardcopy`, from any marketplace, is both turned on in
/// `enabledPlugins` and recorded in Claude Code's installed plugins: a leftover entry for an
/// uninstalled plugin does not count (spec 005 audit). An unreadable record is a problem.
fn plugin_present(r: &mut Report, settings: &Value, installed: &Path) -> Plugin {
    let enabled: Vec<&String> = settings["enabledPlugins"]
        .as_object()
        .map(|m| {
            m.iter()
                .filter(|(k, on)| k.starts_with("hardcopy@") && **on == true)
                .map(|(k, _)| k)
                .collect()
        })
        .unwrap_or_default();
    if enabled.is_empty() {
        return Plugin::Absent;
    }
    let record = match read(installed) {
        Ok(Some(t)) => match serde_json::from_str::<Value>(&t) {
            Ok(v) => v,
            Err(e) => {
                r.add(
                    Level::Problem,
                    format!("{} is not valid JSON ({e})", installed.display()),
                );
                return Plugin::Unknown;
            }
        },
        Ok(None) => Value::Null,
        Err(e) => {
            r.add(
                Level::Problem,
                format!("cannot read {} ({e})", installed.display()),
            );
            return Plugin::Unknown;
        }
    };
    let present = enabled.iter().any(|k| {
        record["plugins"][k.as_str()]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    });
    if present {
        Plugin::Present
    } else {
        Plugin::Absent
    }
}

/// Whether any hook in `settings` runs a Hardcopy binary with the `shell-before` subcommand.
fn shell_hooks_in_settings(settings: &Value) -> bool {
    settings["hooks"].as_object().is_some_and(|events| {
        events
            .values()
            .filter_map(Value::as_array)
            .flatten()
            .filter_map(|group| group["hooks"].as_array())
            .flatten()
            .any(|hook| {
                let binary = hook["command"]
                    .as_str()
                    .and_then(|c| c.rsplit(['\\', '/']).next())
                    .is_some_and(|n| {
                        n.eq_ignore_ascii_case("hardcopy") || n.eq_ignore_ascii_case("hardcopy.exe")
                    });
                binary && hook["args"][0] == "shell-before"
            })
    })
}

/// Whether the plugin installed in `folder` registers the shell hooks in its `hooks/hooks.json`;
/// a missing or unreadable file counts as no.
fn shell_hooks_in_plugin(folder: &Path) -> bool {
    std::fs::read_to_string(folder.join("hooks").join("hooks.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .is_some_and(|v| shell_hooks_in_settings(&v))
}

/// The install folders of the enabled `hardcopy` plugins, from Claude Code's record.
fn plugin_folders(settings: &Value, installed: &Path) -> Vec<PathBuf> {
    let Some(record) = read(installed)
        .ok()
        .flatten()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
    else {
        return Vec::new();
    };
    settings["enabledPlugins"]
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(k, on)| k.starts_with("hardcopy@") && **on == true)
        .filter_map(|(k, _)| record["plugins"][k.as_str()].as_array())
        .flatten()
        .filter_map(|entry| entry["installPath"].as_str().map(PathBuf::from))
        .collect()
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
fn layer_value(r: &mut Report, source: &str, v: &Value, is_managed: bool, managed: &Managed) {
    switches(r, source, v, is_managed, managed);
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

fn switches(r: &mut Report, source: &str, v: &Value, is_managed: bool, managed: &Managed) {
    let note = if is_managed {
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
        // Hooks in managed settings run whatever this says, Hardcopy's among them.
        let level = if managed.hooks.is_empty() {
            Level::Problem
        } else {
            Level::Info
        };
        r.add(
            level,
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

/// The major and minor version in git's `--version` output.
///
/// Read from the first line that starts with `git version`, such as `git version 2.47.1.windows.1`:
/// its first two numbers, with anything after the minor number's digits ignored.
#[must_use]
pub fn git_version(output: &str) -> Option<(u32, u32)> {
    let rest = output
        .lines()
        .find_map(|line| line.trim_start().strip_prefix("git version"))?
        .trim();
    let mut parts = rest.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?;
    let digits = minor
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(minor.len());
    Some((major, minor[..digits].parse().ok()?))
}

/// The report line for git: missing, older than 2.15, unreadable, not answering, or found. While
/// the shell hooks are not registered nothing needs git, so a fault is information, not a problem.
fn git_line(git: Option<&GitProbe>, registered: bool) -> (Level, String) {
    let fault = if registered {
        Level::Problem
    } else {
        Level::Info
    };
    let Some(git) = git else {
        return (
            fault,
            "git not found on PATH; recording shell edits needs git 2.15 or later".to_string(),
        );
    };
    let path = git.path.display();
    if git.timed_out {
        return (
            fault,
            format!(
                "git at {path} did not answer within {} seconds",
                GIT_TIMEOUT.as_secs()
            ),
        );
    }
    match git.output.as_deref().and_then(git_version) {
        None => (fault, format!("git at {path} did not report a version")),
        Some((major, minor)) if (major, minor) < (2, 15) => (
            fault,
            format!(
                "git {major}.{minor} at {path} is older than 2.15, which recording shell edits \
                 needs"
            ),
        ),
        Some((major, minor)) => (Level::Ok, format!("git {major}.{minor} found at {path}")),
    }
}

/// The first git in the folders of `path_var`, run with `--version` for at most
/// [`GIT_TIMEOUT`].
#[must_use]
pub fn probe_git(path_var: Option<OsString>) -> Option<GitProbe> {
    probe_git_with(path_var, &[], GIT_TIMEOUT)
}

/// [`probe_git`] with extra environment variables for git and a time limit; tests use it.
fn probe_git_with(
    path_var: Option<OsString>,
    env: &[(&str, &std::ffi::OsStr)],
    limit: std::time::Duration,
) -> Option<GitProbe> {
    use std::io::Read;
    use std::process::Stdio;
    let name = format!("git{}", std::env::consts::EXE_SUFFIX);
    let path = on_path(&name, path_var, &|p: &Path| p.is_file())?;
    let Ok(mut child) = std::process::Command::new(&path)
        .arg("--version")
        .envs(env.iter().copied())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    else {
        return Some(GitProbe {
            path,
            output: None,
            timed_out: false,
        });
    };
    let started = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() < limit => {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                return Some(GitProbe {
                    path,
                    output: None,
                    timed_out: true,
                });
            }
            Err(_) => break None,
        }
    };
    let mut text = String::new();
    let read = child
        .stdout
        .take()
        .is_some_and(|mut out| out.read_to_string(&mut text).is_ok());
    let output = (status.is_some_and(|s| s.success()) && read).then_some(text);
    Some(GitProbe {
        path,
        output,
        timed_out: false,
    })
}

/// The first `name` in the folders of `path_var`; an empty entry is skipped, so it never stands
/// for the current folder.
#[must_use]
pub fn on_path(
    name: &str,
    path_var: Option<OsString>,
    exists: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    std::env::split_paths(&path_var?)
        .filter(|d| !d.as_os_str().is_empty())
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
    // Claude Code keeps plugins beside the user settings, unless CLAUDE_CODE_PLUGIN_CACHE_DIR
    // moves them.
    let plugins_dir = std::env::var_os("CLAUDE_CODE_PLUGIN_CACHE_DIR").map_or_else(
        || {
            user.parent()
                .map_or_else(|| PathBuf::from("plugins"), |d| d.join("plugins"))
        },
        PathBuf::from,
    );
    Ok(Inputs {
        installed_plugins: plugins_dir.join("installed_plugins.json"),
        user,
        project: project_dir(&std::env::current_dir()?),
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
        git: probe_git(std::env::var_os("PATH")),
    })
}

/// The folder whose `.claude` holds the project settings (spec FR-013).
///
/// The nearest folder from `start` upward that has one, stopping at the git root, or at the
/// drive root outside a repository; `start` itself when none is found.
#[must_use]
pub fn project_dir(start: &Path) -> PathBuf {
    for dir in start.ancestors() {
        if dir.join(".claude").is_dir() {
            return dir.to_path_buf();
        }
        if dir.join(".git").exists() {
            break;
        }
    }
    start.to_path_buf()
}

/// The `Settings` value under a policy key: `Ok(None)` when absent, `Err` when it cannot be
/// read.
#[cfg(windows)]
fn reg_settings(key: &str) -> Result<Option<String>, String> {
    reg_string(key, "Settings")
}

/// Outside Windows there is no registry, so no policy value exists (the unsupported targets
/// must still link; spec 005 audit).
#[cfg(not(windows))]
#[allow(clippy::unnecessary_wraps)]
const fn reg_settings(_key: &str) -> Result<Option<String>, String> {
    Ok(None)
}

#[cfg(windows)]
windows_link::link!("advapi32.dll" "system" fn RegGetValueW(hkey: isize, subkey: *const u16, value: *const u16, flags: u32, kind: *mut u32, data: *mut core::ffi::c_void, size: *mut u32) -> i32);

// The predefined handles are these 32-bit values sign-extended, as winreg.h defines them.
#[cfg(windows)]
const HKEY_CURRENT_USER: isize = 0x8000_0001_u32.cast_signed() as isize;
#[cfg(windows)]
const HKEY_LOCAL_MACHINE: isize = 0x8000_0002_u32.cast_signed() as isize;
/// `RRF_RT_REG_SZ | RRF_RT_REG_EXPAND_SZ`.
#[cfg(windows)]
const STRING_TYPES: u32 = 0x0000_0002 | 0x0000_0004;
#[cfg(windows)]
const ERROR_FILE_NOT_FOUND: i32 = 2;

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// A string value through the Windows registry API (spec FR-013): `Ok(None)` when the key or
/// value is absent, detected by error code so it works in any Windows language.
#[cfg(windows)]
fn reg_string(key: &str, value: &str) -> Result<Option<String>, String> {
    let (root, subkey) = if let Some(rest) = key.strip_prefix(r"HKLM\") {
        (HKEY_LOCAL_MACHINE, rest)
    } else if let Some(rest) = key.strip_prefix(r"HKCU\") {
        (HKEY_CURRENT_USER, rest)
    } else {
        return Err(format!("unsupported registry root in {key}"));
    };
    let (subkey, value) = (wide(subkey), wide(value));
    let mut size: u32 = 0;
    // SAFETY: both strings are NUL-terminated UTF-16 buffers that outlive the call; a null data
    // pointer with a valid size pointer asks only for the size, as documented for RegGetValueW.
    let status = unsafe {
        RegGetValueW(
            root,
            subkey.as_ptr(),
            value.as_ptr(),
            STRING_TYPES,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &raw mut size,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != 0 {
        return Err(format!("registry read failed with error {status}"));
    }
    let mut buf = vec![0u16; (size as usize).div_ceil(2)];
    // SAFETY: `buf` holds at least `size` bytes, and `size` tells the API its length in bytes.
    let status = unsafe {
        RegGetValueW(
            root,
            subkey.as_ptr(),
            value.as_ptr(),
            STRING_TYPES,
            std::ptr::null_mut(),
            buf.as_mut_ptr().cast(),
            &raw mut size,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != 0 {
        return Err(format!("registry read failed with error {status}"));
    }
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    Ok(Some(String::from_utf16_lossy(&buf[..len])))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        crate::test_sweep::sweep_old_sandboxes();
        let d = std::env::temp_dir().join(format!(
            "hardcopy-doctor-{name}-{}-{}",
            std::process::id(),
            crate::test_sweep::started()
        ));
        crate::test_sweep::mark(&d);
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn the_project_folder_is_found_upward_to_the_git_root() {
        let repo = tmp("up");
        std::fs::create_dir_all(repo.join(".git")).expect("git");
        std::fs::create_dir_all(repo.join(".claude")).expect("claude");
        let deep = repo.join("src").join("deep");
        std::fs::create_dir_all(&deep).expect("deep");
        assert_eq!(project_dir(&deep), repo);
    }

    #[test]
    fn the_search_stops_at_the_git_root() {
        let outer = tmp("stop");
        std::fs::create_dir_all(outer.join(".claude")).expect("claude");
        let repo = outer.join("repo");
        std::fs::create_dir_all(repo.join(".git")).expect("git");
        let sub = repo.join("sub");
        std::fs::create_dir_all(&sub).expect("sub");
        assert_eq!(
            project_dir(&sub),
            sub,
            "outer .claude is outside the repository"
        );
    }

    #[test]
    fn outside_a_repository_the_search_goes_up_to_the_drive_root() {
        let top = tmp("norepo");
        std::fs::create_dir_all(top.join(".claude")).expect("claude");
        let sub = top.join("a").join("b");
        std::fs::create_dir_all(&sub).expect("sub");
        assert_eq!(project_dir(&sub), top);
    }

    #[cfg(windows)]
    #[test]
    fn reads_a_string_value_through_the_registry_api() {
        let name = reg_string(
            r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
            "ProductName",
        )
        .expect("readable");
        assert!(name.is_some_and(|n| n.starts_with("Windows")));
    }

    #[cfg(windows)]
    #[test]
    fn an_absent_key_or_value_is_none_in_any_language() {
        assert_eq!(
            reg_string(r"HKCU\SOFTWARE\Policies\HardcopyNoSuchKey", "Settings"),
            Ok(None)
        );
        assert_eq!(
            reg_string(
                r"HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion",
                "HardcopyNoSuchValue"
            ),
            Ok(None)
        );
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

    // Feature 007: git on PATH, 2.15 or later.

    #[test]
    fn git_versions_are_read_from_their_first_two_numbers() {
        assert_eq!(git_version("git version 2.47.1.windows.1\n"), Some((2, 47)));
        assert_eq!(git_version("git version 2.15.0"), Some((2, 15)));
        assert_eq!(git_version("git version 2.14.9"), Some((2, 14)));
        assert_eq!(git_version("not git at all"), None);
        assert_eq!(git_version("git version x.y"), None);
    }

    #[test]
    fn other_git_version_forms_are_read() {
        assert_eq!(git_version("git version 2.15-rc1\n"), Some((2, 15)));
        assert_eq!(
            git_version("git version 2.47.0\nhub version 2.14.2\n"),
            Some((2, 47))
        );
        assert_eq!(
            git_version("wrapper says hello\ngit version 2.30.1\n"),
            Some((2, 30))
        );
        assert_eq!(git_version("git version   2.20.0\r\n"), Some((2, 20)));
    }

    fn at(output: Option<&str>) -> GitProbe {
        GitProbe {
            path: PathBuf::from(r"C:\git\cmd\git.exe"),
            output: output.map(str::to_string),
            timed_out: false,
        }
    }

    #[test]
    fn the_git_line_names_each_case_and_is_information_until_registered() {
        let timed_out = GitProbe {
            timed_out: true,
            ..at(None)
        };
        let cases = [
            (None, "not found on PATH"),
            (Some(at(Some("git version 2.14.0\n"))), "older than 2.15"),
            (Some(at(None)), "did not report a version"),
            (Some(at(Some("garbage"))), "did not report a version"),
            (Some(timed_out), "did not answer within"),
        ];
        for (git, words) in &cases {
            for (registered, level) in [(false, Level::Info), (true, Level::Problem)] {
                let (got, text) = git_line(git.as_ref(), registered);
                assert_eq!(got, level, "{words}, registered {registered}");
                assert!(text.contains(words), "{text}");
            }
        }
        for registered in [false, true] {
            let (level, text) = git_line(Some(&at(Some("git version 2.47.0\n"))), registered);
            assert_eq!(level, Level::Ok);
            assert!(
                text.contains("2.47") && text.contains(r"C:\git\cmd\git.exe"),
                "{text}"
            );
        }
    }

    #[test]
    fn shell_hooks_count_as_registered_in_the_settings_block() {
        let with = serde_json::json!({"hooks": {"PreToolUse": [
            {"matcher": "Bash|PowerShell", "hooks": [{"type": "command", "command": r"C:\hc\hardcopy.exe", "args": ["shell-before"], "timeout": 5}]}
        ]}});
        let without = serde_json::json!({"hooks": {"PreToolUse": [
            {"matcher": "Edit|Write", "hooks": [{"type": "command", "command": r"C:\hc\hardcopy.exe", "args": ["guard"], "timeout": 5}]}
        ]}});
        assert!(shell_hooks_in_settings(&with));
        assert!(!shell_hooks_in_settings(&without));
        assert!(!shell_hooks_in_settings(&serde_json::json!({})));
    }

    #[test]
    fn shell_hooks_count_as_registered_in_the_plugins_hook_file() {
        let with = tmp("pluginwith");
        std::fs::create_dir_all(with.join("hooks")).expect("folder");
        std::fs::write(
            with.join("hooks").join("hooks.json"),
            r#"{"hooks": {"PreToolUse": [{"matcher": "Bash|PowerShell", "hooks": [{"type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bin/hardcopy.exe", "args": ["shell-before"]}]}]}}"#,
        )
        .expect("write");
        let without = tmp("pluginwithout");
        std::fs::create_dir_all(without.join("hooks")).expect("folder");
        std::fs::write(
            without.join("hooks").join("hooks.json"),
            r#"{"hooks": {"Stop": [{"hooks": [{"type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bin/hardcopy.exe", "args": ["stop"]}]}]}}"#,
        )
        .expect("write");
        let missing = tmp("pluginmissing");
        assert!(shell_hooks_in_plugin(&with));
        assert!(!shell_hooks_in_plugin(&without));
        assert!(!shell_hooks_in_plugin(&missing));
    }

    #[test]
    fn an_empty_path_entry_is_not_the_current_folder() {
        let bare_only = |p: &Path| p == Path::new("git.exe");
        assert_eq!(
            on_path("git.exe", Some(OsString::from(r";D:\nowhere")), &bare_only),
            None
        );
    }

    #[test]
    fn git_is_probed_in_the_folders_of_path() {
        let standin = crate::shell::tests::standin();
        let path = || Some(standin.clone().into_os_string());
        let limit = std::time::Duration::from_secs(5);
        let old = probe_git_with(
            path(),
            &[("STANDIN_OUT", std::ffi::OsStr::new("git version 2.14.0\n"))],
            limit,
        )
        .expect("stand-in found");
        assert!(old.path.starts_with(&standin), "{old:?}");
        let (level, text) = git_line(Some(&old), true);
        assert_eq!(level, Level::Problem);
        assert!(text.contains("older than 2.15"), "{text}");
        let current = probe_git_with(
            path(),
            &[("STANDIN_OUT", std::ffi::OsStr::new("git version 2.47.0\n"))],
            limit,
        )
        .expect("stand-in found");
        assert_eq!(git_line(Some(&current), true).0, Level::Ok);
        let failing = probe_git_with(
            path(),
            &[
                ("STANDIN_OUT", std::ffi::OsStr::new("git version 2.47.0\n")),
                ("STANDIN_CODE", std::ffi::OsStr::new("1")),
            ],
            limit,
        )
        .expect("stand-in found");
        assert!(
            git_line(Some(&failing), true)
                .1
                .contains("did not report a version")
        );
        let empty = tmp("emptypath");
        std::fs::create_dir_all(&empty).expect("empty folder");
        assert!(probe_git_with(Some(empty.into_os_string()), &[], limit).is_none());
    }

    #[test]
    fn a_git_that_does_not_answer_in_time_is_stopped_and_reported() {
        let standin = crate::shell::tests::standin();
        let started = std::time::Instant::now();
        let slow = probe_git_with(
            Some(standin.into_os_string()),
            &[
                ("STANDIN_OUT", std::ffi::OsStr::new("git version 2.47.0\n")),
                ("STANDIN_SLEEP_MS", std::ffi::OsStr::new("3000")),
            ],
            std::time::Duration::from_millis(300),
        )
        .expect("stand-in found");
        assert!(slow.timed_out, "{slow:?}");
        assert!(started.elapsed() < std::time::Duration::from_secs(2));
        assert!(
            git_line(Some(&slow), true)
                .1
                .contains("did not answer within")
        );
    }
}
