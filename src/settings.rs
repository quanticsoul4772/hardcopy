//! The hooks block in the Claude Code settings file (contracts/settings-block.md).
//!
//! Strict validity check with `serde_json`, byte-preserving edits with `jsonc-parser`'s CST, and
//! an atomic write through `settings.json.hardcopy-tmp` with a SHA-256 change check.

use jsonc_parser::ParseOptions;
use jsonc_parser::cst::{CstInputValue, CstNode, CstRootNode};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

/// (event, matcher, subcommand, timeout in seconds), as the contract specifies.
pub const EVENTS: [(&str, Option<&str>, &str, u32); 9] = [
    (
        "SessionStart",
        Some("startup|resume|clear|compact|fork"),
        "session-start",
        5,
    ),
    ("UserPromptSubmit", None, "prompt", 5),
    ("PreToolUse", Some("Edit|Write"), "guard", 5),
    ("PreToolUse", Some("Bash|PowerShell"), "shell-before", 5),
    (
        "PostToolUse",
        Some("Edit|Write|AskUserQuestion|Bash|PowerShell"),
        "tool",
        10,
    ),
    ("PostToolUseFailure", Some("Bash|PowerShell"), "tool", 10),
    ("Stop", None, "stop", 10),
    ("PreCompact", None, "pre-compact", 10),
    ("PostCompact", None, "post-compact", 10),
];

/// Why the settings text cannot be edited.
#[derive(Debug, PartialEq, Eq)]
pub enum InstallError {
    /// Not strict JSON; position is 1-based.
    InvalidJson {
        line: usize,
        column: usize,
        message: String,
    },
    /// The file is not UTF-8.
    NotUtf8,
    /// The named value is not a JSON object.
    NotAnObject(&'static str),
    /// The named event's value is not an array.
    NotAnArray(String),
    /// A group on `event` mixes Hardcopy with other commands; `index` is 0-based.
    MixedGroup { event: String, index: usize },
    /// Uninstall found Hardcopy in a mixed group it will not edit; `index` is 0-based.
    MixedGroupLeft { event: String, index: usize },
    /// A key appears twice in one object, so an edit or a reader could use the copy Claude Code
    /// ignores.
    DuplicateKey(String),
}

impl fmt::Display for InstallError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJson {
                line,
                column,
                message,
            } => write!(
                f,
                "is not valid JSON at line {line}, column {column}: {message}"
            ),
            Self::NotUtf8 => write!(f, "is not UTF-8 text"),
            Self::NotAnObject(what) => write!(f, "has {what} that is not a JSON object"),
            Self::NotAnArray(event) => write!(f, "has hooks.{event} that is not an array"),
            Self::DuplicateKey(key) => write!(
                f,
                "has the key {key} more than once; remove the extra copy, then run install again"
            ),
            Self::MixedGroup { event, index } => write!(
                f,
                "has {event} hook group {} mixing Hardcopy with other commands; remove Hardcopy \
                 from that group, then run install again",
                index + 1
            ),
            Self::MixedGroupLeft { event, index } => write!(
                f,
                "has {event} hook group {} mixing Hardcopy with other commands; uninstall does \
                 not edit it, so Hardcopy's hook there would still run. Remove Hardcopy from \
                 that group by hand, then run uninstall again",
                index + 1
            ),
        }
    }
}

/// What `install_file` did.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Installed,
    Current,
}

/// Why `install_file` changed nothing.
#[derive(Debug)]
pub enum Error {
    Settings(InstallError),
    /// The file changed during the edit twice in a row.
    Changed,
    Io {
        path: PathBuf,
        source: io::Error,
    },
}

impl From<InstallError> for Error {
    fn from(e: InstallError) -> Self {
        Self::Settings(e)
    }
}

/// Adds or replaces Hardcopy's groups in `text`. Returns `None` when they are already current.
///
/// # Errors
/// Fails when the text is not strict JSON, has an unexpected shape, or holds a mixed group.
pub fn install_text(text: &str, exe: &str) -> Result<Option<String>, InstallError> {
    install_with(text, exe, &EVENTS)
}

/// One line of the hooks table: (event, matcher, subcommand, timeout in seconds).
type Entry = (&'static str, Option<&'static str>, &'static str, u32);

/// [`install_text`] for any table. An event may have several lines; its groups are written in
/// the table's order. Every subcommand in `table` must also be in [`EVENTS`]: a group is known
/// as Hardcopy's by the subcommands listed there.
fn install_with(text: &str, exe: &str, table: &[Entry]) -> Result<Option<String>, InstallError> {
    let text = if text.trim().is_empty() { "{}" } else { text };
    let value: Value = serde_json::from_str(text).map_err(|e| InstallError::InvalidJson {
        line: e.line(),
        column: e.column(),
        message: e.to_string(),
    })?;
    // serde keeps the last copy of a repeated key and the CST edits the first: refuse duplicates.
    let cst = CstRootNode::parse(text, &ParseOptions::default()).map_err(|e| {
        InstallError::InvalidJson {
            line: 0,
            column: 0,
            message: e.to_string(),
        }
    })?;
    let root = value
        .as_object()
        .ok_or(InstallError::NotAnObject("a top level"))?;
    unique_keys(&cst)?;
    let hooks = match root.get("hooks") {
        None => None,
        Some(Value::Object(h)) => Some(h),
        Some(_) => return Err(InstallError::NotAnObject("a hooks value")),
    };

    // The table's events in its order, each once.
    let mut events: Vec<&str> = Vec::new();
    for &(event, ..) in table {
        if !events.contains(&event) {
            events.push(event);
        }
    }

    let mut current = true;
    let mut ours: Vec<Vec<usize>> = Vec::new();
    for &event in &events {
        let groups: &[Value] = match hooks.and_then(|h| h.get(event)) {
            None => &[],
            Some(Value::Array(a)) => a,
            Some(_) => return Err(InstallError::NotAnArray(event.to_string())),
        };
        let mut mine = Vec::new();
        for (index, group) in groups.iter().enumerate() {
            match classify(group) {
                Kind::Hardcopy => mine.push(index),
                Kind::Mixed => {
                    return Err(InstallError::MixedGroup {
                        event: event.to_string(),
                        index,
                    });
                }
                Kind::Other => {}
            }
        }
        let expected: Vec<Value> = table
            .iter()
            .filter(|(e, ..)| *e == event)
            .map(|&(_, matcher, sub, timeout)| expected_value(matcher, sub, timeout, exe))
            .collect();
        current &= mine.len() == expected.len()
            && mine.iter().zip(&expected).all(|(&i, e)| groups[i] == *e);
        ours.push(mine);
    }
    if current {
        return Ok(None);
    }

    let hooks = cst.object_value_or_set().object_value_or_set("hooks");
    for (event, mine) in events.into_iter().zip(ours) {
        let array = hooks.array_value_or_set(event);
        let elements = array.elements();
        // The CST elements are in the same order as the serde array classified above; every
        // index is taken from the array as it stood before the first removal.
        for index in mine {
            elements[index].clone().remove();
        }
        for &(_, matcher, sub, timeout) in table.iter().filter(|(e, ..)| *e == event) {
            array.append(group_input(matcher, sub, timeout, exe));
        }
    }
    Ok(Some(cst.to_string()))
}

/// Installs into the settings file at `path`, creating it and its folder when missing.
///
/// # Errors
/// See [`Error`]; nothing is changed on any error.
pub fn install_file(path: &Path, exe: &str) -> Result<Outcome, Error> {
    install_file_with(path, exe, || {})
}

/// [`install_file`] with `between` called after the temporary file is written and before the
/// change check, so tests can simulate a concurrent write.
///
/// # Errors
/// See [`install_file`].
pub fn install_file_with(path: &Path, exe: &str, between: impl FnMut()) -> Result<Outcome, Error> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    std::fs::create_dir_all(dir).map_err(|source| Error::Io {
        path: dir.to_path_buf(),
        source,
    })?;
    let changed = edit_file_with(path, |text| install_text(text, exe), between)?;
    Ok(if changed {
        Outcome::Installed
    } else {
        Outcome::Current
    })
}

/// Removes Hardcopy's groups from `text`, then any event array and `hooks` object left empty.
/// Returns `None` when there is nothing to remove. Mixed groups are never edited.
///
/// # Errors
/// Fails when the text is not strict JSON, has a duplicate key, or holds a mixed group.
pub fn uninstall_text(text: &str) -> Result<Option<String>, InstallError> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let value: Value = serde_json::from_str(text).map_err(|e| InstallError::InvalidJson {
        line: e.line(),
        column: e.column(),
        message: e.to_string(),
    })?;
    let cst = CstRootNode::parse(text, &ParseOptions::default()).map_err(|e| {
        InstallError::InvalidJson {
            line: 0,
            column: 0,
            message: e.to_string(),
        }
    })?;
    let Some(obj) = cst.object_value() else {
        return Ok(None);
    };
    unique_keys(&cst)?;
    let Some(hooks) = obj.object_value("hooks") else {
        return Ok(None);
    };
    let Some(hooks_value) = value.get("hooks").and_then(Value::as_object) else {
        return Ok(None);
    };
    // A mixed group is never edited, so Hardcopy's hook in it would keep running: change nothing
    // and say so (spec FR-002).
    if let Some((event, index)) = mixed_groups(&value).into_iter().next() {
        return Err(InstallError::MixedGroupLeft { event, index });
    }

    let mut removed = false;
    for prop in hooks.properties() {
        let name = prop.name().and_then(|n| n.decoded_value().ok());
        let (Some(array), Some(groups)) = (
            prop.array_value(),
            name.and_then(|n| hooks_value.get(&n))
                .and_then(Value::as_array),
        ) else {
            continue;
        };
        // CST elements and the serde array are in the same order; duplicate keys are refused.
        for (element, group) in array.elements().into_iter().zip(groups) {
            if matches!(classify(group), Kind::Hardcopy) {
                element.remove();
                removed = true;
            }
        }
    }
    if !removed {
        return Ok(None);
    }
    for prop in hooks.properties() {
        if prop.array_value().is_some_and(|a| a.elements().is_empty()) {
            prop.remove();
        }
    }
    if hooks.properties().is_empty()
        && let Some(p) = obj.get("hooks")
    {
        p.remove();
    }
    Ok(Some(cst.to_string()))
}

/// Uninstalls from the settings file at `path`. Returns whether anything was removed; a
/// missing file is left missing.
///
/// # Errors
/// See [`Error`]; nothing is changed on any error.
pub fn uninstall_file(path: &Path) -> Result<bool, Error> {
    uninstall_file_with(path, || {})
}

/// [`uninstall_file`] with the same test hook as [`install_file_with`].
///
/// # Errors
/// See [`uninstall_file`].
pub fn uninstall_file_with(path: &Path, between: impl FnMut()) -> Result<bool, Error> {
    edit_file_with(path, uninstall_text, between)
}

/// Applies `edit` through `<file>.hardcopy-tmp` and a rename, starting over once when the file
/// changes during the edit (SHA-256 check) and refusing on a second change. Returns whether the
/// file was changed.
fn edit_file_with(
    path: &Path,
    edit: impl Fn(&str) -> Result<Option<String>, InstallError>,
    mut between: impl FnMut(),
) -> Result<bool, Error> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let mut tmp_name = path.file_name().unwrap_or_default().to_os_string();
    tmp_name.push(".hardcopy-tmp");
    let tmp = dir.join(tmp_name);

    for _attempt in 0..2 {
        let original = read_or_empty(path)?;
        let text = std::str::from_utf8(&original).map_err(|_| InstallError::NotUtf8)?;
        // A leading byte-order mark is accepted and written back (spec FR-001).
        let (mark, text) = text
            .strip_prefix('\u{feff}')
            .map_or(("", text), |rest| ("\u{feff}", rest));
        let Some(new_text) = edit(text)? else {
            return Ok(false);
        };
        std::fs::write(&tmp, format!("{mark}{new_text}")).map_err(|source| Error::Io {
            path: tmp.clone(),
            source,
        })?;
        between();
        let now = match read_or_empty(path) {
            Ok(b) => b,
            Err(e) => {
                let _ = std::fs::remove_file(&tmp);
                return Err(e);
            }
        };
        if Sha256::digest(&now) != Sha256::digest(&original) {
            let _ = std::fs::remove_file(&tmp);
            continue;
        }
        return std::fs::rename(&tmp, path)
            .map(|()| true)
            .map_err(|source| {
                let _ = std::fs::remove_file(&tmp);
                Error::Io {
                    path: path.to_path_buf(),
                    source,
                }
            });
    }
    Err(Error::Changed)
}

/// Refuses a repeated key in any object of the document, naming it by its path, such as
/// `hooks.Stop[0].matcher`: serde keeps the last copy and the CST edits the first.
fn unique_keys(cst: &CstRootNode) -> Result<(), InstallError> {
    fn walk(node: &CstNode, at: &str) -> Result<(), InstallError> {
        if let Some(obj) = node.as_object() {
            let mut seen = std::collections::HashSet::new();
            for prop in obj.properties() {
                let Some(name) = prop.name().and_then(|n| n.decoded_value().ok()) else {
                    continue;
                };
                let here = if at.is_empty() {
                    name.clone()
                } else {
                    format!("{at}.{name}")
                };
                if !seen.insert(name) {
                    return Err(InstallError::DuplicateKey(here));
                }
                if let Some(value) = prop.value() {
                    walk(&value, &here)?;
                }
            }
        } else if let Some(arr) = node.as_array() {
            for (i, element) in arr.elements().iter().enumerate() {
                walk(element, &format!("{at}[{i}]"))?;
            }
        }
        Ok(())
    }
    cst.value().map_or(Ok(()), |v| walk(&v, ""))
}

fn read_or_empty(path: &Path) -> Result<Vec<u8>, Error> {
    match std::fs::read(path) {
        Ok(b) => Ok(b),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(source) => Err(Error::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

/// Checks the shape Claude Code expects in a settings file.
///
/// No duplicate key at any depth, an object root and `hooks` value, and an
/// array for each event. Invalid JSON passes here; the caller reports it with its parse position.
///
/// # Errors
/// The first shape problem found.
pub fn shape(text: &str) -> Result<(), InstallError> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.trim().is_empty() {
        return Ok(());
    }
    let Ok(value) = serde_json::from_str::<Value>(text) else {
        return Ok(());
    };
    let root = value
        .as_object()
        .ok_or(InstallError::NotAnObject("a top level"))?;
    if let Ok(cst) = CstRootNode::parse(text, &ParseOptions::default()) {
        unique_keys(&cst)?;
    }
    match root.get("hooks") {
        None => Ok(()),
        Some(Value::Object(hooks)) => hooks
            .iter()
            .find(|(_, groups)| !groups.is_array())
            .map_or(Ok(()), |(event, _)| {
                Err(InstallError::NotAnArray(event.clone()))
            }),
        Some(_) => Err(InstallError::NotAnObject("a hooks value")),
    }
}

/// Whether any group, pure or mixed, on any event runs a Hardcopy command.
#[must_use]
pub fn has_hardcopy_hook(settings: &Value) -> bool {
    settings
        .get("hooks")
        .and_then(Value::as_object)
        .is_some_and(|hooks| {
            hooks
                .values()
                .filter_map(Value::as_array)
                .flatten()
                .any(|g| !matches!(classify(g), Kind::Other))
        })
}

/// The hooks install would write that no layer in `layers` registers, as `Event subcommand` with
/// the matcher's names that are not covered.
///
/// Groups may be split, merged or spread over layers, as managed settings are written by hand. A
/// matcher with other characters than names and `|` is a pattern; it is taken to cover them.
#[must_use]
pub fn missing_hooks(layers: &[&Value]) -> Vec<String> {
    let covers = |group: &Value, name: &str| {
        let m = group.get("matcher").and_then(Value::as_str).unwrap_or("");
        let names = m
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '|');
        m.is_empty() || !names || m.split('|').any(|x| x == name)
    };
    EVENTS
        .iter()
        .filter_map(|(event, matcher, sub, _)| {
            let groups: Vec<&Value> = layers
                .iter()
                .filter_map(|v| v["hooks"][*event].as_array())
                .flatten()
                .filter(|g| {
                    g["hooks"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .any(|h| is_hardcopy_hook(h) && h["args"][0] == *sub)
                })
                .collect();
            let Some(matcher) = matcher else {
                return groups.is_empty().then(|| format!("{event} {sub}"));
            };
            let left: Vec<&str> = matcher
                .split('|')
                .filter(|name| !groups.iter().any(|g| covers(g, name)))
                .collect();
            (!left.is_empty()).then(|| format!("{event} {sub} ({})", left.join("|")))
        })
        .collect()
}

/// Every group, on any event, that mixes Hardcopy with other commands: (event, 0-based index).
#[must_use]
pub fn mixed_groups(settings: &Value) -> Vec<(String, usize)> {
    let Some(hooks) = settings.get("hooks").and_then(Value::as_object) else {
        return Vec::new();
    };
    hooks
        .iter()
        .filter_map(|(event, groups)| Some((event, groups.as_array()?)))
        .flat_map(|(event, groups)| {
            groups
                .iter()
                .enumerate()
                .filter(|(_, g)| matches!(classify(g), Kind::Mixed))
                .map(move |(i, _)| (event.clone(), i))
        })
        .collect()
}

/// Keys inside Hardcopy's own groups that install would not write, as `Event: key`, sorted.
/// Install replaces such a group, so these are the keys it drops (spec FR-001).
#[must_use]
pub fn user_keys_in_hardcopy_groups(settings: &Value) -> Vec<String> {
    const GROUP: [&str; 2] = ["matcher", "hooks"];
    const HOOK: [&str; 4] = ["type", "command", "args", "timeout"];
    let Some(hooks) = settings.get("hooks").and_then(Value::as_object) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (event, groups) in hooks {
        for group in groups.as_array().into_iter().flatten() {
            if !matches!(classify(group), Kind::Hardcopy) {
                continue;
            }
            let group_keys = group.as_object().into_iter().flat_map(|o| o.keys());
            let hook_keys = group
                .get("hooks")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_object)
                .flat_map(|o| o.keys().filter(|k| !HOOK.contains(&k.as_str())));
            for key in group_keys
                .filter(|k| !GROUP.contains(&k.as_str()))
                .chain(hook_keys)
            {
                out.push(format!("{event}: {key}"));
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

enum Kind {
    Hardcopy,
    Mixed,
    Other,
}

/// A group is Hardcopy's when every hook names a Hardcopy binary with a Hardcopy subcommand.
fn classify(group: &Value) -> Kind {
    let hooks = group
        .get("hooks")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    let ours = hooks.iter().filter(|h| is_hardcopy_hook(h)).count();
    match ours {
        0 => Kind::Other,
        n if n == hooks.len() => Kind::Hardcopy,
        _ => Kind::Mixed,
    }
}

fn is_hardcopy_hook(hook: &Value) -> bool {
    let binary = hook
        .get("command")
        .and_then(Value::as_str)
        .and_then(|c| c.rsplit(['\\', '/']).next())
        .is_some_and(|name| {
            name.eq_ignore_ascii_case("hardcopy") || name.eq_ignore_ascii_case("hardcopy.exe")
        });
    let subcommand = hook
        .get("args")
        .and_then(|a| a.get(0))
        .and_then(Value::as_str)
        .is_some_and(|s| EVENTS.iter().any(|(_, _, sub, _)| *sub == s));
    binary && subcommand
}

fn expected_value(matcher: Option<&str>, sub: &str, timeout: u32, exe: &str) -> Value {
    let hook = json!({"type": "command", "command": exe, "args": [sub], "timeout": timeout});
    matcher.map_or_else(
        || json!({"hooks": [hook]}),
        |m| json!({"matcher": m, "hooks": [hook]}),
    )
}

fn group_input(matcher: Option<&str>, sub: &str, timeout: u32, exe: &str) -> CstInputValue {
    let hook = CstInputValue::Object(vec![
        ("type".into(), "command".into()),
        ("command".into(), exe.into()),
        ("args".into(), CstInputValue::Array(vec![sub.into()])),
        ("timeout".into(), timeout.into()),
    ]);
    let mut fields = Vec::new();
    if let Some(m) = matcher {
        fields.push(("matcher".into(), m.into()));
    }
    fields.push(("hooks".into(), CstInputValue::Array(vec![hook])));
    CstInputValue::Object(fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXE: &str = r"C:\tools\hardcopy.exe";

    /// Another program's group on `PreToolUse`, laid out as the CST writes a settings file.
    const WITH_OTHER: &str = "{\n  \"hooks\": {\n    \"PreToolUse\": [\n      { \"hooks\": [{ \"type\": \"command\", \"command\": \"user-cmd\" }] }\n    ]\n  },\n  \"model\": \"x\"\n}";

    /// Today's table with an extra group on `PreToolUse`.
    fn two_on_one_event() -> Vec<(&'static str, Option<&'static str>, &'static str, u32)> {
        let mut table = EVENTS.to_vec();
        table.insert(4, ("PreToolUse", Some("Read"), "guard", 5));
        table
    }

    fn expected_pre_tool_use() -> Vec<Value> {
        vec![
            expected_value(Some("Edit|Write"), "guard", 5, EXE),
            expected_value(Some("Bash|PowerShell"), "shell-before", 5, EXE),
            expected_value(Some("Read"), "guard", 5, EXE),
        ]
    }

    /// Hardcopy's groups on `event`, in the order they stand in the array.
    fn hardcopy_groups(text: &str, event: &str) -> Vec<Value> {
        let v: Value = serde_json::from_str(text).expect("json");
        v["hooks"][event]
            .as_array()
            .expect("array")
            .iter()
            .filter(|g| matches!(classify(g), Kind::Hardcopy))
            .cloned()
            .collect()
    }

    #[test]
    fn a_fresh_install_writes_every_group_of_an_event_in_table_order() {
        let out = install_with("{}", EXE, &two_on_one_event())
            .expect("install")
            .expect("changed");
        assert_eq!(hardcopy_groups(&out, "PreToolUse"), expected_pre_tool_use());
        assert_eq!(
            hardcopy_groups(&out, "Stop"),
            vec![expected_value(None, "stop", 10, EXE)]
        );
    }

    #[test]
    fn a_repeat_install_with_two_groups_on_one_event_changes_nothing() {
        let table = two_on_one_event();
        let once = install_with("{}", EXE, &table)
            .expect("install")
            .expect("changed");
        assert_eq!(install_with(&once, EXE, &table).expect("again"), None);
    }

    #[test]
    fn an_upgrade_from_one_group_keeps_it_once_and_leaves_the_rest_alone() {
        let today = install_text(WITH_OTHER, EXE)
            .expect("install")
            .expect("changed");
        let out = install_with(&today, EXE, &two_on_one_event())
            .expect("upgrade")
            .expect("changed");
        assert_eq!(hardcopy_groups(&out, "PreToolUse"), expected_pre_tool_use());
        assert_eq!(
            uninstall_text(&out).expect("uninstall").expect("removed"),
            WITH_OTHER,
            "bytes outside Hardcopy's groups changed"
        );
    }

    #[test]
    fn stray_groups_on_one_event_are_replaced_by_the_table() {
        let stray = |matcher: &str| json!({"matcher": matcher, "hooks": [{"type": "command", "command": EXE, "args": ["guard"], "timeout": 5}]});
        let text =
            json!({"hooks": {"PreToolUse": [stray("A"), stray("B"), stray("C")]}}).to_string();
        let out = install_with(&text, EXE, &two_on_one_event())
            .expect("install")
            .expect("changed");
        assert_eq!(hardcopy_groups(&out, "PreToolUse"), expected_pre_tool_use());
    }

    #[test]
    fn groups_in_another_order_are_rewritten_in_table_order() {
        let mut reversed = expected_pre_tool_use();
        reversed.reverse();
        let text = json!({"hooks": {"PreToolUse": reversed}}).to_string();
        let out = install_with(&text, EXE, &two_on_one_event())
            .expect("install")
            .expect("changed");
        assert_eq!(hardcopy_groups(&out, "PreToolUse"), expected_pre_tool_use());
    }

    #[test]
    fn another_programs_group_between_stray_groups_survives_byte_for_byte() {
        let stray = format!(
            "{{ \"matcher\": \"A\", \"hooks\": [{{ \"type\": \"command\", \"command\": {}, \"args\": [\"guard\"] }}] }}",
            serde_json::to_string(EXE).expect("json string")
        );
        let text = WITH_OTHER.replace(
            "      { \"hooks\": [{ \"type\": \"command\", \"command\": \"user-cmd\" }] }\n",
            &format!(
                "      {stray},\n      {{ \"hooks\": [{{ \"type\": \"command\", \"command\": \"user-cmd\" }}] }},\n      {stray}\n"
            ),
        );
        assert_ne!(text, WITH_OTHER, "the fixture holds the stray groups");
        let out = install_with(&text, EXE, &two_on_one_event())
            .expect("install")
            .expect("changed");
        assert_eq!(hardcopy_groups(&out, "PreToolUse"), expected_pre_tool_use());
        assert_eq!(
            uninstall_text(&out).expect("uninstall").expect("removed"),
            WITH_OTHER
        );
    }

    #[test]
    fn a_block_with_another_programs_group_between_hardcopys_is_current() {
        let table = two_on_one_event();
        let once = install_with("{}", EXE, &table)
            .expect("install")
            .expect("changed");
        let mut v: Value = serde_json::from_str(&once).expect("json");
        v["hooks"]["PreToolUse"]
            .as_array_mut()
            .expect("array")
            .insert(
                1,
                json!({"hooks": [{"type": "command", "command": "user-cmd"}]}),
            );
        assert_eq!(
            install_with(&v.to_string(), EXE, &table).expect("again"),
            None
        );
    }

    #[test]
    fn install_then_uninstall_with_two_groups_on_one_event_gives_the_file_back() {
        let installed = install_with(WITH_OTHER, EXE, &two_on_one_event())
            .expect("install")
            .expect("changed");
        assert_eq!(
            uninstall_text(&installed)
                .expect("uninstall")
                .expect("removed"),
            WITH_OTHER
        );
    }
}
