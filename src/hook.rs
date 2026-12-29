//! The seven hook subcommands (contracts/hook-io.md).
//!
//! Every invocation returns normally so the process exits 0 (constitution II). A [`Fault`] or a
//! caught panic becomes a `systemMessage` on stdout, every time, and an error log line whenever
//! the log can be written.

use crate::budget::{self, Variant};
use crate::detect;
use crate::errlog::{Entry as LogEntry, ErrLog};
use crate::fingerprint;
use crate::kept;
use crate::ledger::{self, Ledger, NewEntry, NowInput};
use crate::paths::{self, redacted_path};
use crate::payload::{self, Payload};
use crate::redact;
use crate::revert;
use crate::session;
use crate::snapshot::{self, Snapshot};
use crate::state::{self, Item};
use crate::time;
use crate::trail::{Dropped, Edit, Entry, Text, Trail, Warning};
use crate::transcript;
use std::io::{self, Write};
use std::panic::AssertUnwindSafe;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Longest stored prompt, message or summary text, marker included: 16 KiB.
pub const MAX_TEXT: usize = 16 * 1024;

/// A hook subcommand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    SessionStart,
    Prompt,
    Guard,
    Tool,
    Stop,
    PreCompact,
    PostCompact,
    /// Feature 007: the before-state of a Bash or PowerShell call.
    ShellBefore,
}

impl Event {
    /// The event for a subcommand name, or `None` when it is not a hook subcommand.
    #[must_use]
    pub fn from_subcommand(name: &str) -> Option<Self> {
        Some(match name {
            "session-start" => Self::SessionStart,
            "prompt" => Self::Prompt,
            "guard" => Self::Guard,
            "tool" => Self::Tool,
            "stop" => Self::Stop,
            "pre-compact" => Self::PreCompact,
            "post-compact" => Self::PostCompact,
            "shell-before" => Self::ShellBefore,
            _ => return None,
        })
    }

    /// The trail `event` value.
    const fn trail_name(self) -> &'static str {
        match self {
            Self::SessionStart => "session_start",
            Self::Prompt => "prompt",
            Self::Guard => "guard",
            Self::Tool => "tool",
            Self::Stop => "stop",
            Self::PreCompact => "pre_compact",
            Self::PostCompact => "post_compact",
            Self::ShellBefore => "shell_before",
        }
    }
}

/// Why an invocation recorded nothing.
#[derive(Debug)]
pub enum Fault {
    ReadStdin(io::Error),
    Malformed(serde_json::Error),
    Missing(&'static str),
    BadSessionId,
    NoDataDir,
    Clock(jiff::Error),
    Write(io::Error),
    Panic,
    SnapshotWrite(io::Error),
    SnapshotRead(String),
    Ledger(io::Error),
    /// DECISIONS.md exists but cannot be read; the working state is built without it.
    LedgerRead(io::Error),
    TrailRead(io::Error),
    /// The payload's `cwd` is empty; the entry is still recorded (spec FR-007a).
    EmptyCwd,
    /// A guard payload has no `cwd`; the warning and its entry still stand (004 review).
    NoCwd,
    EditedFileRead(io::Error),
    /// The transcript exists but cannot be read; mid-turn text is skipped (003 analyze decision).
    TranscriptRead(io::Error),
    /// A shell call's `tool_use_id` breaks the session id's rule (007 FR-003).
    BadCallId,
    /// git could not list the repository's files for a shell call.
    Git(String),
    /// The before-state of a shell call could not be written.
    BeforeStateWrite(io::Error),
    /// `tool` found no before-state for a shell call inside a repository.
    NoBeforeState,
    /// The before-state of a shell call could not be read or parsed.
    BeforeStateRead(String),
    /// Neither the call's folder nor the stored root leads to the before-state's repository.
    RepoGone,
    /// A changed file was recorded by path only; the detail says why.
    NotCompared(String),
    /// HEAD moved during a shell call and the commit before it could not be read (research R3).
    EarlierCommit(String),
    /// A stopped `tool` left a `.recording` that a later shell hook found (second review K04).
    RecordingCutOff,
    /// The call's repository was found from a working folder given as a Volume-GUID path (Q19).
    VolumeGuidPath,
}

impl Fault {
    /// Whether this fault kept the event's trail entry from being written (spec FR-010b).
    /// Snapshot, ledger and trail-read faults happen beside a recorded entry.
    const fn loses_event(&self) -> bool {
        !matches!(
            self,
            Self::SnapshotRead(_)
                | Self::SnapshotWrite(_)
                | Self::Ledger(_)
                | Self::LedgerRead(_)
                | Self::TrailRead(_)
                | Self::EditedFileRead(_)
                | Self::TranscriptRead(_)
                | Self::EmptyCwd
                | Self::NoCwd
                // A shell fault is not a lost event (007 FR-006).
                | Self::BadCallId
                | Self::Git(_)
                | Self::BeforeStateWrite(_)
                | Self::NoBeforeState
                | Self::BeforeStateRead(_)
                | Self::RepoGone
                | Self::NotCompared(_)
                | Self::EarlierCommit(_)
                // A stopped recording found later is not a lost event of this call.
                | Self::RecordingCutOff
                | Self::VolumeGuidPath
        )
    }

    /// What failed, for the message: "could not record <event>" when the entry was lost,
    /// otherwise the step beside the recorded entry (analyze decision).
    fn lead(&self, event: &str) -> String {
        match self {
            Self::SnapshotWrite(_) => format!("could not save the snapshot during {event}"),
            Self::SnapshotRead(_) => format!("could not read the snapshot during {event}"),
            Self::Ledger(_) => format!("could not save the ledger during {event}"),
            Self::LedgerRead(_) => format!("could not read the ledger during {event}"),
            Self::TrailRead(_) => format!("could not read the trail during {event}"),
            Self::EditedFileRead(_) => format!("could not read the edited file during {event}"),
            Self::TranscriptRead(_) => format!("could not read the transcript during {event}"),
            Self::EmptyCwd | Self::NoCwd => format!("recorded {event} without its folder"),
            Self::NotCompared(_) => format!("recorded a file by path only during {event}"),
            Self::RecordingCutOff => "found a stopped recording".to_string(),
            _ => format!("could not record {event}"),
        }
    }

    /// The fault kind shown in the message and stored in the error log.
    fn kind(&self) -> String {
        match self {
            Self::ReadStdin(_) => "stdin not readable".into(),
            Self::Malformed(_) => "payload is not valid JSON".into(),
            Self::Missing(field) => format!("payload has no {field}"),
            Self::BadSessionId => "session_id is not 1 to 128 letters, digits, _ or -".into(),
            Self::NoDataDir => "USERPROFILE is not set".into(),
            Self::Clock(_) => "system clock out of range".into(),
            Self::Write(e) if e.kind() == io::ErrorKind::TimedOut => {
                "trail lock busy for 2 seconds".into()
            }
            Self::Write(_) => "trail not writable".into(),
            Self::Panic => "internal error".into(),
            Self::SnapshotWrite(_) => "snapshot not writable".into(),
            Self::SnapshotRead(_) => "snapshot unreadable".into(),
            Self::Ledger(_) => "ledger not writable".into(),
            Self::LedgerRead(_) => "ledger not readable".into(),
            Self::TrailRead(_) => "trail not readable".into(),
            Self::EmptyCwd => "payload has an empty cwd".into(),
            Self::NoCwd => "payload has no cwd".into(),
            Self::EditedFileRead(_) => "edited file not readable".into(),
            Self::TranscriptRead(_) => "transcript not readable".into(),
            Self::BadCallId => "tool_use_id is not 1 to 128 letters, digits, _ or -".into(),
            Self::Git(_) => "git could not list the repository's files".into(),
            Self::BeforeStateWrite(_) => "before-state not writable".into(),
            Self::NoBeforeState => "no before-state for this call".into(),
            Self::BeforeStateRead(_) => "before-state unreadable".into(),
            Self::RepoGone => "the call's repository was not found again".into(),
            Self::NotCompared(_) => "a changed file was recorded by path only".into(),
            Self::EarlierCommit(_) => "the commit before the call could not be read".into(),
            Self::RecordingCutOff => "an earlier call's recording was cut off".into(),
            Self::VolumeGuidPath => {
                "shell edits are not recorded in a repository given as a volume GUID path".into()
            }
        }
    }

    /// The OS error after redaction, or a parse position; never payload text.
    fn detail(&self) -> Option<String> {
        let raw = match self {
            Self::Write(e) if e.kind() == io::ErrorKind::TimedOut => return None,
            Self::ReadStdin(e)
            | Self::Write(e)
            | Self::SnapshotWrite(e)
            | Self::Ledger(e)
            | Self::LedgerRead(e)
            | Self::TrailRead(e)
            | Self::EditedFileRead(e)
            | Self::TranscriptRead(e)
            | Self::BeforeStateWrite(e) => e.to_string(),
            Self::SnapshotRead(message)
            | Self::Git(message)
            | Self::BeforeStateRead(message)
            | Self::NotCompared(message)
            | Self::EarlierCommit(message) => message.clone(),
            Self::Malformed(e) => format!("line {}, column {}", e.line(), e.column()),
            Self::Clock(e) => e.to_string(),
            _ => return None,
        };
        Some(redact::redact(&raw).text)
    }
}

/// A marker older than this belongs to an invocation that was cut off.
const STALE: Duration = Duration::from_secs(30);
/// A `.recording` file older than this was left by a stopped shell `tool` (second review K04).
const RECORDING_STALE: Duration = Duration::from_mins(1);
/// A before-state, marker or temporary copy older than this is deleted by the next shell hook.
const SHELL_STALE: Duration = Duration::from_hours(24);
/// When `PostToolUse` stops examining files and counts the rest (spec Edge Cases; second review
/// K04; T045).
const POSTTOOL_DEADLINE: Duration = Duration::from_secs(8);
/// The most characters a shell reversion notice may hold (007 FR-010; T060).
const NOTICE_CHARS: usize = 2_000;
/// The most candidate files `PostToolUse` examines for one call, held-only files included
/// (FR-011; T045).
const CANDIDATE_LIMIT: usize = 1_000;
/// The most line fingerprints one file entry may carry (FR-013; T045).
const PER_FILE_FINGERPRINTS: usize = 10_000;
/// The largest serialized file entry, in bytes (FR-013; T045).
const PER_FILE_ENTRY_BYTES: usize = 512 * 1024;
/// The most serialized entry bytes one call writes before the rest are path only (FR-013; T045).
const PER_CALL_ENTRY_BYTES: usize = 2 * 1024 * 1024;
/// The most raw bytes one file may have and still be fingerprinted for a call's before-state
/// (FR-013; T045).
const BEFORE_FILE_BYTES: u64 = 2 * 1024 * 1024;
/// The most lines one file may have and still be fingerprinted for a call's before-state
/// (FR-013; T045).
const BEFORE_FILE_LINES: usize = 10_000;
/// The most raw bytes one before-state fingerprints in total (FR-013; T045).
const BEFORE_RAW_BYTES: u64 = 16 * 1024 * 1024;
/// The largest serialized before-state, in bytes (FR-013; T045).
const BEFORE_STATE_BYTES: usize = 10 * 1024 * 1024;

/// One invocation's state: who to report for, what to clean up, what to say.
struct Ctx {
    data: Option<PathBuf>,
    session: String,
    marker: Option<PathBuf>,
    messages: Vec<String>,
    /// The working-state block session-start injects.
    context: Option<String>,
    /// The instruction block pre-compact prints for the compactor.
    instructions: Option<String>,
    /// On the shell path of `tool`, whose faults are never lost events (007 FR-006).
    shell: bool,
    /// The `hookEventName` a shell call's notice is reported under (007 FR-010).
    output_event: Option<String>,
}

impl Ctx {
    fn log_path(&self) -> Option<PathBuf> {
        self.data.as_ref().map(|d| d.join("errors.log"))
    }

    /// Adds a line in the fault template (contracts/hook-io.md); `lead` says what failed, such as
    /// "could not record prompt".
    fn message(&mut self, lead: &str, kind: &str, detail: Option<&str>) {
        let detail = detail.map(|d| format!(" ({d})")).unwrap_or_default();
        let details = self
            .log_path()
            .map(|p| format!(" Details in {}.", p.display()))
            .unwrap_or_default();
        self.messages
            .push(format!("Hardcopy {lead}: {kind}{detail}.{details}"));
    }

    /// Appends to the error log; a log that cannot be written is skipped, the message stays.
    fn log(&self, ts: String, event: &str, kind: &str, detail: String, lost: bool) {
        if let Some(path) = self.log_path() {
            let _ = ErrLog::new(path).append(&LogEntry {
                ts,
                session: self.session.clone(),
                event: event.to_string(),
                kind: kind.to_string(),
                detail,
                lost,
            });
        }
    }

    fn fault(&mut self, event: &str, fault: &Fault) {
        self.fault_counted(event, fault, fault.loses_event());
    }

    /// [`Self::fault`] with the error log's `lost` flag given: one missed event is counted once
    /// even when two faults stopped it (analyze decision, spec 001 FR-010b).
    fn fault_counted(&mut self, event: &str, fault: &Fault, lost: bool) {
        let kind = fault.kind();
        let detail = fault.detail();
        self.message(&fault.lead(event), &kind, detail.as_deref());
        self.log(
            time::now().unwrap_or_default(),
            event,
            &kind,
            detail.unwrap_or_default(),
            lost,
        );
    }

    /// Reports and deletes this session's markers older than [`STALE`], other than `own`.
    /// Best effort: an unreadable folder or marker is skipped.
    /// Runs before this invocation creates its own marker, so a stale marker left under a reused
    /// process id is still reported.
    fn cut_offs(&mut self, dir: &Path, session: &str) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let prefix = format!("{session}.");
        for path in entries.filter_map(|e| e.ok().map(|e| e.path())) {
            let is_marker = path
                .file_name()
                .and_then(|n| n.to_str())
                .and_then(|n| n.strip_prefix(&prefix))
                .and_then(|rest| rest.strip_suffix(".running"))
                .is_some_and(|pid| !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit()));
            if !is_marker {
                continue;
            }
            let Ok(mtime) = std::fs::metadata(&path).and_then(|m| m.modified()) else {
                continue;
            };
            if mtime.elapsed().unwrap_or_default() <= STALE {
                continue; // a live sibling
            }
            // Only the invocation whose delete succeeds reports it, so parallel siblings that
            // both saw the marker report it once.
            if std::fs::remove_file(&path).is_err() {
                continue;
            }
            self.message(
                "could not record earlier event",
                "cut off before finishing",
                None,
            );
            // Logged now so the next gap counts it; the detail keeps the marker's time, which
            // the gap uses as its start.
            let started = time::rfc3339_utc(mtime).unwrap_or_default();
            self.log(
                time::now().unwrap_or_default(),
                "earlier event",
                "cut_off",
                started,
                true,
            );
        }
    }
}

/// Runs one hook invocation and prints any fault message. Always returns, so the process exits
/// 0.
pub fn run(event: Event) {
    let handler: fn(Event, &mut Ctx) -> Result<(), Fault> = match event {
        Event::Guard => guard,
        Event::ShellBefore => shell_before,
        _ => record,
    };
    if let Some(out) = invoke(event, paths::data_dir(), handler) {
        // A closed stdout must not turn into a non-zero exit.
        let _ = writeln!(io::stdout(), "{out}");
    }
}

/// Runs `handler` inside `catch_unwind`, removes the invocation's marker, and turns a fault or
/// panic into a message and an error log line. Returns the stdout JSON, if any.
fn invoke(
    event: Event,
    data: Option<PathBuf>,
    handler: impl FnOnce(Event, &mut Ctx) -> Result<(), Fault>,
) -> Option<String> {
    let mut ctx = Ctx {
        data,
        session: String::new(),
        marker: None,
        messages: Vec::new(),
        context: None,
        instructions: None,
        shell: false,
        output_event: None,
    };
    // Every lock wait in this run shares one 2-second budget, well inside the hook timeout.
    crate::errlog::start_deadline(Duration::from_secs(2));
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| handler(event, &mut ctx)));
    if let Some(marker) = ctx.marker.take() {
        let _ = std::fs::remove_file(marker);
    }
    let fault = match result {
        Ok(Ok(())) => None,
        Ok(Err(f)) => Some(f),
        Err(_) => Some(Fault::Panic),
    };
    if let Some(f) = fault {
        let lost = !ctx.shell && counts_lost(event, &f);
        ctx.fault_counted(event.trail_name(), &f, lost);
    }
    crate::errlog::clear_deadline();
    // PreCompact stdout is the compactor's instruction channel, JSON included (research.md R2):
    // plain text only, the instruction block then any fault lines.
    if event == Event::PreCompact {
        let lines: Vec<String> = ctx.instructions.into_iter().chain(ctx.messages).collect();
        return (!lines.is_empty()).then(|| lines.join("\n"));
    }
    let mut out = serde_json::Map::new();
    if let Some(block) = ctx.context {
        // Reference context only: never a permission decision (constitution II).
        let name = ctx
            .output_event
            .as_deref()
            .unwrap_or(if event == Event::Guard {
                "PreToolUse"
            } else {
                "SessionStart"
            });
        out.insert(
            "hookSpecificOutput".into(),
            serde_json::json!({ "hookEventName": name, "additionalContext": block }),
        );
    }
    if !ctx.messages.is_empty() {
        out.insert("systemMessage".into(), ctx.messages.join("\n").into());
    }
    (!out.is_empty()).then(|| serde_json::Value::Object(out).to_string())
}

fn record(event: Event, ctx: &mut Ctx) -> Result<(), Fault> {
    let bytes = payload::read_stdin().map_err(Fault::ReadStdin)?;
    let p = match payload::parse(&bytes) {
        Ok(p) => p,
        // Beside `PostToolUseFailure`, Claude Code can send a second `PostToolUse` for the same
        // failed shell call whose `tool_response` is text, not an object (research R9). It is
        // skipped whole: nothing recorded, nothing logged, nothing said, and the call's
        // before-state and markers are left for the failure event, which records its changes.
        // Only the type of `tool_response` is examined; its text is never read.
        Err(e) => {
            if event == Event::Tool && payload::is_shell_text_response(&bytes) {
                return Ok(());
            }
            return Err(Fault::Malformed(e));
        }
    };
    // Decided first, so no fault of a shell call counts as a lost event (007 FR-006).
    ctx.shell =
        event == Event::Tool && matches!(p.tool_name.as_deref(), Some("Bash" | "PowerShell"));
    if ctx.shell {
        ctx.output_event = Some(
            p.hook_event_name
                .as_deref()
                .filter(|name| matches!(*name, "PostToolUse" | "PostToolUseFailure"))
                .unwrap_or("PostToolUse")
                .to_string(),
        );
    }
    // A background call records nothing; drop any before-state a normal shell-before left
    // (T022 review; 007 FR-003, F06).
    if ctx.shell && p.tool_input.as_ref().is_some_and(|i| i.run_in_background) {
        discard_background(ctx, &p);
        return Ok(());
    }
    let session = p
        .session_id
        .as_deref()
        .ok_or(Fault::Missing("session_id"))?;
    if !session::is_valid(session) {
        return Err(Fault::BadSessionId);
    }
    ctx.session = session.to_string();
    let data = ctx.data.clone().ok_or(Fault::NoDataDir)?;
    let trail_dir = data.join("trail");
    ctx.cut_offs(&trail_dir, session);
    // A shell call has no in-progress marker: a stopped one is not a lost event (research R11).
    if ctx.shell {
        return shell_tool(ctx, &p, session, &data, &trail_dir);
    }
    // PreCompact still saves the snapshot when the trail cannot be written (analyze decision).
    let mut entry_fault = None;
    match create_marker(&trail_dir, session).map_err(Fault::Write) {
        Ok(marker) => ctx.marker = Some(marker),
        Err(f) if event == Event::PreCompact => entry_fault = Some(f),
        Err(f) => return Err(f),
    }
    if event == Event::Stop && p.stop_hook_active {
        return Ok(()); // a Stop hook's continuation, not a new turn end
    }
    // A marker fault is shown even when the payload then fails too (analyze decision).
    let built = build(event, &p, session).inspect_err(|_| {
        if let Some(f) = &entry_fault {
            // The payload fault returned next counts the lost event.
            ctx.fault_counted(event.trail_name(), f, false);
        }
    });
    let Some(mut entry) = built? else {
        return Ok(());
    };
    // The folder as given, where the repository's ledger is looked for.
    let folder = paths::normalize(p.cwd.as_deref().unwrap_or_default());
    if let Some(f) = entry_fault {
        save_snapshot(ctx, &data, &trail_dir, session, &entry, &folder, true);
        return Err(f);
    }
    if event == Event::SessionStart {
        // Before this invocation's own entry exists, so a current snapshot is not seen as stale.
        // The same lowercased documented value the trail stores (spec FR-005).
        let source = entry.source.clone().unwrap_or_default();
        ctx.context = inject(ctx, &data, &trail_dir, session, &source, &entry, &folder);
    }
    if event == Event::PostCompact {
        let summary = p.compact_summary.as_deref().unwrap_or_default();
        entry.dropped = dropped_items(ctx, &data, session, &entry.cwd_key, summary);
    }
    let appended = Trail::new(trail_dir.clone())
        .append_after_gap(&entry, &ErrLog::new(data.join("errors.log")))
        .map_err(Fault::Write);
    // The snapshot comes from earlier entries, so it is saved and the compactor instructed even
    // when this entry could not be recorded (analyze decision, FR-001, FR-007).
    if event == Event::PreCompact {
        let failed = appended.is_err();
        save_snapshot(ctx, &data, &trail_dir, session, &entry, &folder, failed);
    }
    appended?;
    let empty_cwd = p.cwd.as_deref().is_some_and(|c| c.trim().is_empty());
    if empty_cwd {
        ctx.fault(event.trail_name(), &Fault::EmptyCwd);
    }
    // No folder means no repository to find; an empty path would resolve to the current folder.
    if !empty_cwd && matches!(event, Event::Prompt | Event::Tool | Event::Stop) {
        let cwd = paths::normalize(p.cwd.as_deref().unwrap_or_default());
        if let Some(repo) = ledger::find_repo(Path::new(&cwd)) {
            update_ledger(ctx, event, &p, &entry, &trail_dir, &Ledger::new(&repo));
        }
    }
    Ok(())
}

/// Feature 004: before an Edit or Write, warns when it adds back lines an earlier Edit in this
/// session removed from the same file, and records the warning. Creates no in-progress marker.
fn guard(_event: Event, ctx: &mut Ctx) -> Result<(), Fault> {
    let bytes = payload::read_stdin().map_err(Fault::ReadStdin)?;
    let p = payload::parse(&bytes).map_err(Fault::Malformed)?;
    // A missing tool name is a malformed payload (spec FR-007, audit decision).
    let tool = required(p.tool_name.as_ref(), "tool_name")?.as_str();
    if tool != "Edit" && tool != "Write" {
        return Ok(()); // the matcher sends only Edit and Write
    }
    let session = p
        .session_id
        .as_deref()
        .ok_or(Fault::Missing("session_id"))?;
    if !session::is_valid(session) {
        return Err(Fault::BadSessionId);
    }
    ctx.session = session.to_string();
    let input = p.tool_input.as_ref().ok_or(Fault::Missing("tool_input"))?;
    let raw_path = required(input.file_path.as_ref(), "tool_input.file_path")?;
    // No warning from an incomplete payload: a missing text field is a fault (spec FR-007).
    let added = if tool == "Edit" {
        revert::added_lines(
            Some(required(input.old_string.as_ref(), "tool_input.old_string")?.as_str()),
            required(input.new_string.as_ref(), "tool_input.new_string")?,
        )
    } else {
        revert::added_lines(
            None,
            required(input.content.as_ref(), "tool_input.content")?,
        )
    };
    if !added.iter().any(|(_, text)| revert::qualifies(text)) {
        return Ok(());
    }
    let data = ctx.data.clone().ok_or(Fault::NoDataDir)?;
    let trail_dir = data.join("trail");
    if let Some(e) = unreadable_trail(&trail_dir, session) {
        return Err(Fault::TrailRead(e));
    }
    let entries = state::session_entries(&trail_dir, session);
    let mut redactions = 0;
    // Stored exactly as `tool` stores `edit.path`, so the two compare equal.
    let path = redacted_path(raw_path, &mut redactions);
    let path_key = paths::file_key(raw_path);
    let mut standing = revert::standing_removals(&entries, &path, &path_key);
    // A move within the turn, and a line the file already holds (restored outside the session),
    // are not reversions (spec audit). The file is hashed line by line and never stored.
    for f in revert::moved(&entries, &path, &path_key) {
        standing.remove(&f);
    }
    let mut returning = revert::returning(added, &standing);
    if returning.is_empty() {
        return Ok(());
    }
    // Read only when a line returns. A file not created yet holds no lines; any other read
    // error is a fault with no warning. The path is read as matching normalizes it (004 analyze).
    match std::fs::read(paths::backslashed(raw_path)) {
        Ok(on_disk) => {
            let held: std::collections::HashSet<String> =
                crate::fingerprint::file_lines(&on_disk).collect();
            returning.retain(|r| !held.contains(&r.fingerprint));
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(Fault::EditedFileRead(e)),
    }
    // Shown as the trail stores it, redacted part by part (004 analyze).
    let Some(w) = revert::warning(&path, &returning, &jiff::tz::TimeZone::system()) else {
        return Ok(());
    };
    ctx.context = Some(w.text);
    let raw_cwd = p.cwd.as_deref().unwrap_or_default();
    let entry = Entry {
        ts: time::now().map_err(Fault::Clock)?,
        event: Event::Guard.trail_name(),
        session: session.to_string(),
        cwd_key: paths::cwd_key(&paths::normalize(raw_cwd)),
        cwd: redacted_path(raw_cwd, &mut redactions),
        warning: Some(Warning {
            path,
            path_key,
            lines: w.lines,
            removed_at: w.removed_at,
            warned: w.warned,
        }),
        redactions,
        ..Entry::default()
    };
    Trail::new(trail_dir)
        .append_after_gap(&entry, &ErrLog::new(data.join("errors.log")))
        .map_err(Fault::Write)?;
    // Reported once the entry is written, as the recording hooks report it; the warning still
    // stands (004 analyze and review).
    if p.cwd.is_none() {
        ctx.fault(Event::Guard.trail_name(), &Fault::NoCwd);
    } else if raw_cwd.trim().is_empty() {
        ctx.fault(Event::Guard.trail_name(), &Fault::EmptyCwd);
    }
    Ok(())
}

/// A shell call's `tool_use_id`, held to the session id's rule (007 FR-003).
fn call_id(p: &Payload) -> Result<&str, Fault> {
    let id = required(p.tool_use_id.as_ref(), "tool_use_id")?;
    if session::is_valid(id) {
        Ok(id.as_str())
    } else {
        Err(Fault::BadCallId)
    }
}

/// Whether `raw` is a Volume-GUID path such as `\\?\Volume{…}\…` or `\\.\Volume{…}\…`, with
/// either slash and any case (spec Clarifications Q19). Other device paths are not covered.
fn is_volume_guid_path(raw: &str) -> bool {
    let normalized = raw
        .trim()
        .trim_matches('"')
        .replace('/', "\\")
        .to_ascii_lowercase();
    normalized.starts_with(r"\\?\volume{") || normalized.starts_with(r"\\.\volume{")
}

/// Feature 007: before a Bash or PowerShell call, writes the before-state of the repository the
/// call works in (data model "Before-state file"). Outside a repository it writes the empty
/// "no repository" marker and nothing else; a fault after the call id is known leaves a `.fault`
/// marker so the after hook stays silent (FR-006; data model "Markers").
fn shell_before(_event: Event, ctx: &mut Ctx) -> Result<(), Fault> {
    let bytes = payload::read_stdin().map_err(Fault::ReadStdin)?;
    let p = payload::parse(&bytes).map_err(Fault::Malformed)?;
    // A background call gets no before-state and no comparison (007 FR-003, F06).
    if p.tool_input.as_ref().is_some_and(|i| i.run_in_background) {
        return Ok(());
    }
    let session = p
        .session_id
        .as_deref()
        .ok_or(Fault::Missing("session_id"))?;
    if !session::is_valid(session) {
        return Err(Fault::BadSessionId);
    }
    ctx.session = session.to_string();
    let id = call_id(&p)?;
    let data = ctx.data.clone().ok_or(Fault::NoDataDir)?;
    let dir = data.join("shell");
    clean_shell_dir(&dir);
    clean_stopped_recordings(ctx, Event::ShellBefore.trail_name(), &dir, session, id);
    let Some(root) = crate::shell::repo_root(p.cwd.as_deref().unwrap_or_default()) else {
        // Outside a repository the silent marker is the only write, and no git runs (FR-006).
        write_marker(&dir, session, id, "norepo");
        return Ok(());
    };
    let result = if is_volume_guid_path(p.cwd.as_deref().unwrap_or_default()) {
        // A repository found from a Volume-GUID path is not recorded; the fault marker written
        // below keeps `tool` silent (spec Clarifications Q19).
        Err(Fault::VolumeGuidPath)
    } else {
        write_before_state(ctx, root, session, id, &dir)
    };
    if result.is_err() {
        // The after hook finds the marker and stays silent, so the call shows one fault (Q9).
        write_marker(&dir, session, id, "fault");
    }
    result
}

/// Writes an empty marker the after hook deletes: `.norepo` outside a repository, `.fault` after
/// a fault (data model "Markers"). Best effort: when it cannot be written, each hook reports the
/// call once instead (second review C03).
fn write_marker(dir: &Path, session: &str, id: &str, kind: &str) {
    let _ = std::fs::create_dir_all(dir);
    let _ = std::fs::File::create(dir.join(format!("{session}.{id}.{kind}")));
}

/// Writes the call's before-state; its fault is left to the caller to mark (data model).
fn write_before_state(
    ctx: &Ctx,
    root: crate::shell::Root,
    session: &str,
    id: &str,
    dir: &Path,
) -> Result<(), Fault> {
    use crate::shell::{BeforeFile, BeforeState};
    let status = crate::shell::status(&root.root).map_err(|e| Fault::Git(format!("{e:?}")))?;
    let git = |e: crate::shell::Error| Fault::Git(format!("{e:?}"));
    let head = crate::shell::head(&root.root).map_err(git)?;
    // Read with no commit too: an orphan branch's log already holds the repository's moves.
    let head_log = crate::shell::head_log(&root.root).map_err(git)?.len();
    let mut unreadable = 0;
    let (kept, left, left_out_entries) = crate::shell::capped_paths(&status, crate::shell::CAP);
    let left_out: Vec<String> = left
        .into_iter()
        .map(|rel| paths::file_key(&crate::shell::shell_path(&root.root, rel)))
        .collect();
    let mut bounds = BeforeBounds {
        raw_bytes: 0,
        past_total: false,
    };
    let mut files: Vec<BeforeFile> = Vec::new();
    for rel in kept {
        let path = root.root.join(rel);
        let full = crate::shell::shell_path(&root.root, rel);
        // Missing and folder-replaces-file count 0 toward the total (FR-013).
        let raw = std::fs::symlink_metadata(&path)
            .ok()
            .filter(|meta| !meta.is_dir())
            .map_or(0, |meta| meta.len());
        files.push(hold_file(&path, &full, raw, &mut bounds, &mut unreadable));
    }
    let ts = time::now().map_err(Fault::Clock)?;
    if unreadable > 0 {
        // One log line and no message: the call goes on with these files unfingerprinted.
        ctx.log(
            ts.clone(),
            Event::ShellBefore.trail_name(),
            "unreadable before the call",
            format!("{unreadable} not-clean file(s) could not be read"),
            false,
        );
    }
    let mut state = BeforeState {
        v: 1,
        ts,
        repo: root.stored,
        repo_key: root.key,
        root: root.given,
        files,
        unreadable,
        left_out,
        left_out_entries,
        head: Some(head),
        head_log,
    };
    let json = trim_before_state(&mut state)?;
    std::fs::create_dir_all(dir).map_err(Fault::BeforeStateWrite)?;
    // Written under a temporary name and renamed, so `tool` never reads half a file.
    let temp = dir.join(format!("{session}.{id}.json.{}.tmp", std::process::id()));
    std::fs::write(&temp, json).map_err(Fault::BeforeStateWrite)?;
    std::fs::rename(&temp, dir.join(format!("{session}.{id}.json"))).map_err(|e| {
        let _ = std::fs::remove_file(&temp);
        Fault::BeforeStateWrite(e)
    })
}

/// The before-state's running raw-byte total and whether it is past its total-size bound
/// (FR-013).
struct BeforeBounds {
    raw_bytes: u64,
    past_total: bool,
}

/// One file's before-state entry, within the before-state's per-file and running bounds
/// (FR-013): `fingerprinted` false and no lines when it is over them.
fn hold_file(
    path: &Path,
    full: &str,
    raw: u64,
    bounds: &mut BeforeBounds,
    unreadable: &mut usize,
) -> crate::shell::BeforeFile {
    use crate::shell::Fingerprint;
    let (mut lines, mut fingerprinted) = if bounds.past_total || raw > BEFORE_FILE_BYTES {
        (Vec::new(), false)
    } else {
        match crate::shell::fingerprint_file(path) {
            Ok(Fingerprint::Lines(lines)) => (lines, true),
            // Deleted before the call: a call that re-creates it adds every line.
            Ok(Fingerprint::Missing) => (Vec::new(), true),
            // A folder where git lists a file: the file is gone, as if deleted.
            Ok(Fingerprint::NotText) if is_real_dir(path) => (Vec::new(), true),
            Ok(Fingerprint::NotText) => (Vec::new(), false),
            Err(_) => {
                *unreadable += 1;
                (Vec::new(), false)
            }
        }
    };
    if fingerprinted {
        if lines.len() > BEFORE_FILE_LINES {
            lines.clear();
            fingerprinted = false;
        } else if bounds.raw_bytes.saturating_add(raw) > BEFORE_RAW_BYTES {
            bounds.past_total = true;
            lines.clear();
            fingerprinted = false;
        } else {
            bounds.raw_bytes += raw;
        }
    }
    crate::shell::BeforeFile {
        path: redacted_path(full, &mut 0),
        open: paths::redacted_unlowered(full, &mut 0),
        path_key: paths::file_key(full),
        lines,
        fingerprinted,
    }
}

/// Trims fingerprinted files from the end until the serialized before-state is within its budget
/// (FR-013); returns the JSON bytes to write.
fn trim_before_state(state: &mut crate::shell::BeforeState) -> Result<Vec<u8>, Fault> {
    trim_before_state_with(state, |state| {
        serde_json::to_vec(state).map_err(|e| Fault::BeforeStateWrite(e.into()))
    })
}

/// [`trim_before_state`] with the serializer given, so a test can count the work.
fn trim_before_state_with(
    state: &mut crate::shell::BeforeState,
    serialize: impl Fn(&crate::shell::BeforeState) -> Result<Vec<u8>, Fault>,
) -> Result<Vec<u8>, Fault> {
    let initial = serialize(state)?;
    if initial.len() <= BEFORE_STATE_BYTES {
        return Ok(initial);
    }
    let fingerprinted: Vec<usize> = state
        .files
        .iter()
        .enumerate()
        .filter(|(_, file)| file.fingerprinted)
        .map(|(i, _)| i)
        .collect();
    if fingerprinted.is_empty() {
        return Ok(initial);
    }
    // The serialized size falls as more trailing fingerprinted files are cleared, so find the
    // smallest number that fits by binary search rather than reserializing once per file.
    let mut lo = 0;
    let mut hi = fingerprinted.len();
    while lo < hi {
        let mid = lo.midpoint(hi);
        let saved = clear_last(state, &fingerprinted, mid);
        let size = serialize(state).map(|json| json.len());
        restore(state, saved);
        if size? <= BEFORE_STATE_BYTES {
            hi = mid;
        } else {
            lo = mid + 1;
        }
    }
    drop(clear_last(state, &fingerprinted, lo));
    serialize(state)
}

/// Clears the last `count` fingerprinted files and returns their lines so [`restore`] can put them
/// back; the caller drops them to keep the clearing.
fn clear_last(
    state: &mut crate::shell::BeforeState,
    fingerprinted: &[usize],
    count: usize,
) -> Vec<(usize, Vec<String>)> {
    let start = fingerprinted.len() - count;
    let mut saved = Vec::with_capacity(count);
    for &i in &fingerprinted[start..] {
        let lines = std::mem::take(&mut state.files[i].lines);
        state.files[i].fingerprinted = false;
        saved.push((i, lines));
    }
    saved
}

/// Puts back the lines [`clear_last`] took, marking the files fingerprinted again.
fn restore(state: &mut crate::shell::BeforeState, saved: Vec<(usize, Vec<String>)>) {
    for (i, lines) in saved {
        state.files[i].lines = lines;
        state.files[i].fingerprinted = true;
    }
}

/// Feature 007: `tool` on a Bash or PowerShell call records each file the call changed, compared
/// with the before-state (research R3), and regenerates NOW.md once. A marker for the call is
/// deleted first and the hook stays silent (data model "Markers"); once read, the before-state is
/// deleted on every way out, faults included.
fn shell_tool(
    ctx: &mut Ctx,
    p: &Payload,
    session: &str,
    data: &Path,
    trail_dir: &Path,
) -> Result<(), Fault> {
    use crate::shell::BeforeState;
    let id = call_id(p)?;
    let dir = data.join("shell");
    clean_shell_dir(&dir);
    clean_stopped_recordings(ctx, Event::Tool.trail_name(), &dir, session, id);
    // The before hook already reported this call, or it began outside a repository: delete the
    // marker and stay silent, wherever this payload's folder is (Q9, G01).
    if take_markers(&dir, session, id) {
        return Ok(());
    }
    let cwd = p.cwd.as_deref().unwrap_or_default();
    let state_path = dir.join(format!("{session}.{id}.json"));
    let raw = match std::fs::read(&state_path) {
        Ok(raw) => raw,
        // shell-before writes no before-state outside a repository.
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return match crate::shell::repo_root(cwd) {
                Some(_) => Err(Fault::NoBeforeState),
                None => Ok(()),
            };
        }
        Err(e) => {
            let _ = std::fs::remove_file(&state_path);
            return Err(Fault::BeforeStateRead(e.to_string()));
        }
    };
    // Renamed while recording, so a stopped hook leaves a `.recording` the next one reports
    // (data model "Lifecycle"; second review K04).
    let recording = dir.join(format!("{session}.{id}.recording"));
    if let Err(e) = std::fs::rename(&state_path, &recording) {
        return Err(Fault::BeforeStateRead(e.to_string()));
    }
    // The rename keeps the before-state's mtime, which belongs to the call's start; refresh it so
    // a parallel hook does not take this live recording for a stopped one (second review K04).
    if let Ok(file) = std::fs::OpenOptions::new().write(true).open(&recording) {
        let _ = file.set_modified(std::time::SystemTime::now());
    }
    let _remove = RemoveOnDrop(recording);
    serde_json::from_slice::<BeforeState>(&raw)
        .map_err(|e| Fault::BeforeStateRead(e.to_string()))
        .and_then(|s| {
            if s.v == 1 {
                Ok(s)
            } else {
                Err(Fault::BeforeStateRead(format!("version {}", s.v)))
            }
        })
        .and_then(|before| {
            let mut now: fn() -> std::time::Instant = std::time::Instant::now;
            record_shell(ctx, p, session, data, trail_dir, &mut now, &before)
        })
}

/// Deletes the call's `.fault` and `.norepo` markers; true when one was found (data model
/// "Markers"). Best effort: a marker that cannot be deleted is left for the one-day cleanup.
fn take_markers(dir: &Path, session: &str, id: &str) -> bool {
    let mut found = false;
    for kind in ["fault", "norepo"] {
        let path = dir.join(format!("{session}.{id}.{kind}"));
        if path.is_file() {
            found = true;
            let _ = std::fs::remove_file(&path);
        }
    }
    found
}

/// A background `tool` records nothing; it drops the before-state and markers a normal
/// `shell-before` left, best effort and silently (T022 review; 007 FR-003, F06).
fn discard_background(ctx: &Ctx, p: &Payload) {
    let Some(session) = p.session_id.as_deref().filter(|id| session::is_valid(id)) else {
        return;
    };
    let Some(id) = p.tool_use_id.as_deref().filter(|id| session::is_valid(id)) else {
        return;
    };
    let Some(data) = ctx.data.as_deref() else {
        return;
    };
    let dir = data.join("shell");
    let _ = std::fs::remove_file(dir.join(format!("{session}.{id}.json")));
    take_markers(&dir, session, id);
}

/// Deletes old before-states, markers and temporary copies in the shell folder, for any session
/// (data model "Lifecycle"; spec FR-008).
fn clean_shell_dir(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.filter_map(|entry| entry.ok().map(|entry| entry.path())) {
        let Some(name) = path.file_name().and_then(std::ffi::OsStr::to_str) else {
            continue;
        };
        let extension = name.rsplit_once('.').map(|(_, rest)| rest);
        let old = extension.is_some_and(|ext| {
            ["json", "fault", "norepo", "tmp"]
                .into_iter()
                .any(|known| ext.eq_ignore_ascii_case(known))
        });
        if !old {
            continue;
        }
        let Ok(mtime) = std::fs::metadata(&path).and_then(|meta| meta.modified()) else {
            continue;
        };
        if mtime.elapsed().unwrap_or_default() <= SHELL_STALE {
            continue;
        }
        let _ = std::fs::remove_file(&path);
    }
}

/// Reports and deletes other calls' `.recording` files older than [`RECORDING_STALE`], one fault
/// per file whose removal succeeds (data model "Lifecycle"; second review K04).
fn clean_stopped_recordings(ctx: &mut Ctx, event: &str, dir: &Path, session: &str, id: &str) {
    let own = format!("{session}.{id}.recording");
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for path in entries.filter_map(|entry| entry.ok().map(|entry| entry.path())) {
        let Some(name) = path.file_name().and_then(std::ffi::OsStr::to_str) else {
            continue;
        };
        if name == own.as_str() || !name.ends_with(".recording") {
            continue;
        }
        let Ok(mtime) = std::fs::metadata(&path).and_then(|meta| meta.modified()) else {
            continue;
        };
        if mtime.elapsed().unwrap_or_default() <= RECORDING_STALE {
            continue; // a sibling call still recording
        }
        // Only the invocation whose delete succeeds reports it, so parallel siblings report once.
        if std::fs::remove_file(&path).is_err() {
            continue;
        }
        ctx.fault(event, &Fault::RecordingCutOff);
    }
}

/// Deletes its file when dropped, so a before-state goes on every way out of `tool`, a panic
/// included.
struct RemoveOnDrop(PathBuf);

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// The repository of the call's before-state (data model "Finding the repository after the
/// call"): the folder's own when its key matches, else the stored root when its key matches.
fn call_repo(cwd: &str, before: &crate::shell::BeforeState) -> Option<crate::shell::Root> {
    crate::shell::repo_root(cwd)
        .filter(|r| r.key == before.repo_key)
        .or_else(|| crate::shell::repo_root(&before.root).filter(|r| r.key == before.repo_key))
}

/// One file to compare: key, file to read, path to record, redactions, before lines (`Err`:
/// recorded by path only, with the fault to show when there is one).
type ShellItem = (
    String,
    PathBuf,
    Shown,
    usize,
    Result<Vec<String>, Option<Fault>>,
);

/// A shell entry's path: redacted already, or redacted only once the file is found changed, since
/// redacting resolves the path on disk.
enum Shown {
    Raw(String),
    Redacted(String),
    /// A held file that was read: its path as given, resolved if it still exists when recorded,
    /// else the path stored before the call.
    Held(String, String),
}

/// Whether `path` is a real folder, not a link to one (spec Clarifications Q18).
fn is_real_dir(path: &Path) -> bool {
    std::fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_dir())
}

/// A shell entry's recorded path: a link to a folder keeps its own path, while every other path
/// is resolved as an Edit path is (spec Clarifications Q18).
fn shown_path(raw: &str, redactions: &mut usize) -> String {
    let path = Path::new(raw);
    let link_to_folder = std::fs::symlink_metadata(path)
        .is_ok_and(|meta| meta.file_type().is_symlink())
        && std::fs::metadata(path).is_ok_and(|meta| meta.is_dir());
    if link_to_folder {
        paths::redacted_as_given(raw, redactions)
    } else {
        redacted_path(raw, redactions)
    }
}

/// The held files git no longer lists after the call (for example restored by
/// `git checkout --`), once per key, each read by its path as given (`open`, so a link is read as
/// itself), and only when it is unredacted, absolute and under the stored repository root, as
/// resolved or as given; the root as given counts only while it still leads to the repository
/// (`root_ok`) (FR-002, FR-003, data model).
fn held_only(
    before: &crate::shell::BeforeState,
    listed: &std::collections::HashSet<String>,
    redactions: usize,
    root_ok: bool,
) -> Vec<ShellItem> {
    let under = |root: &str| format!("{}\\", root.trim_end_matches('\\').to_lowercase());
    let (resolved, given) = (under(&before.repo), under(&before.root));
    let mut seen = std::collections::HashSet::new();
    before
        .files
        .iter()
        .filter(|f| {
            f.fingerprinted && !listed.contains(&f.path_key) && seen.insert(f.path_key.as_str())
        })
        .map(|f| {
            let open = if f.open.is_empty() { &f.path } else { &f.open };
            let lower = open.to_lowercase();
            let markers = open.matches("[REDACTED:").count();
            let refused = if markers > 0 {
                Some("its stored path holds a redacted part")
            } else if !Path::new(open).is_absolute() {
                Some("its stored path is not absolute")
            } else if lower.starts_with(&resolved) {
                None
            } else if !lower.starts_with(&given) {
                Some("its stored path lies outside the repository")
            } else if !root_ok {
                Some("the folder the call began in no longer leads to the repository")
            } else {
                None
            };
            let baseline = refused.map_or_else(
                || Ok(f.lines.clone()),
                |why| Err(Some(Fault::NotCompared(why.to_string()))),
            );
            // Recorded as Edit paths are, resolved (FR-002); a refused file under the path stored
            // before the call, which no later change on disk can redirect.
            let (shown, count) = if refused.is_some() {
                let stored = f.path.matches("[REDACTED:").count();
                (Shown::Redacted(f.path.clone()), redactions + stored)
            } else {
                (Shown::Held(open.clone(), f.path.clone()), redactions)
            };
            (
                f.path_key.clone(),
                PathBuf::from(open),
                shown,
                count,
                baseline,
            )
        })
        .collect()
}

/// One candidate per key, since a staged case-only rename lists both paths under one key: the one
/// whose path HEAD holds, so a rename the call makes compares with HEAD's content, else the first.
fn one_per_key<'a>(
    candidates: Vec<(&'a str, String, String)>,
    committed: &std::collections::HashMap<&str, crate::shell::Committed>,
) -> Vec<(&'a str, String, String)> {
    let in_head = |rel: &str| {
        matches!(
            committed.get(rel),
            Some(crate::shell::Committed::Content(_))
        )
    };
    let mut at: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
    let mut kept: Vec<(&str, String, String)> = Vec::new();
    for candidate in candidates {
        if let Some(&i) = at.get(&candidate.1) {
            if !in_head(kept[i].0) && in_head(candidate.0) {
                kept[i] = candidate;
            }
        } else {
            at.insert(candidate.1.clone(), kept.len());
            kept.push(candidate);
        }
    }
    kept
}

/// The files git lists after the call, each with its before lines: from the before-state when it
/// held the file, else from HEAD (research R3).
fn listed_items(
    candidates: Vec<(&str, String, String)>,
    held: &std::collections::HashMap<&str, &crate::shell::BeforeFile>,
    committed: &std::collections::HashMap<&str, crate::shell::Committed>,
    root: &Path,
    redactions: usize,
) -> Vec<ShellItem> {
    use crate::shell::Committed;
    let mut items = Vec::new();
    for (rel, key, full) in candidates {
        let baseline = match (held.get(key.as_str()), committed.get(rel)) {
            // Not compared: a file with no fingerprints that was already not clean (R3).
            (Some(f), _) if !f.fingerprinted => continue,
            (Some(f), _) => Ok(f.lines.clone()),
            // Binary or over 10 MiB in HEAD: its path only, as for a file on disk (R8).
            (None, Some(Committed::Content(bytes))) => {
                crate::shell::fingerprint_bytes(bytes).ok_or(None)
            }
            (None, Some(Committed::TooLarge)) => Err(None),
            (None, Some(Committed::NotQueried)) => Err(Some(Fault::NotCompared(
                "its path holds a line break".to_string(),
            ))),
            (None, _) => Ok(Vec::new()),
        };
        // Keyed on the before-state's root and recorded as the file read, resolved (FR-002,
        // FR-002a); a file that is gone keeps the unresolved path its key is built on.
        let read = root.join(rel);
        let mut count = redactions;
        let shown = if read.exists() {
            Shown::Raw(read.display().to_string())
        } else {
            Shown::Redacted(paths::redacted_as_given(&full, &mut count))
        };
        items.push((key, read, shown, count, baseline));
    }
    items
}

/// The root the keys of git-listed files are built on, so they match the keys shell-before built
/// (FR-002a): the found root when the after-hook gave the repository as before (the stored root is
/// trimmed and lowercased) or redaction altered the stored root, else the stored root.
fn key_root(before: &crate::shell::BeforeState, found: &crate::shell::Root) -> PathBuf {
    if before.root == found.given || before.root.contains("[REDACTED:") {
        found.root.clone()
    } else {
        PathBuf::from(&before.root)
    }
}

/// How HEAD moved during a shell call (research R3).
enum HeadMove {
    /// HEAD is where it was, or the before-state was written before it stored HEAD.
    Still,
    /// The call's own commits, amends, reverts or cherry-picks since the earlier commit (empty
    /// for a first commit).
    Own(String),
    /// A move from the earlier commit to commits that already existed.
    Existing(String),
}

/// The texts with which HEAD's log begins an entry for a move that is the call's own.
const OWN_MOVES: [&str; 5] = [
    "commit:",
    "commit (amend):",
    "commit (initial):",
    "revert:",
    "cherry-pick:",
];

/// How HEAD moved in `repo` since `before`: by the entries HEAD's log gained, else by the time
/// test. A failed read of HEAD's log or the earlier commit is [`Fault::EarlierCommit`].
fn head_move(repo: &Path, before: &crate::shell::BeforeState) -> Result<HeadMove, Fault> {
    let Some(earlier) = before.head.clone() else {
        return Ok(HeadMove::Still);
    };
    let now = crate::shell::head(repo).map_err(|e| Fault::Git(format!("{e:?}")))?;
    if now == earlier {
        return Ok(HeadMove::Still);
    }
    if now.is_empty() {
        return Ok(HeadMove::Existing(earlier));
    }
    let lost = |e: crate::shell::Error| Fault::EarlierCommit(format!("{e:?}"));
    let log = crate::shell::head_log(repo).map_err(lost)?;
    let added = log.len().saturating_sub(before.head_log);
    let own = if added > 0 {
        log[..added].iter().all(|entry| {
            // A checkout, a branch creation and the like leave HEAD's commit unchanged; they do
            // not stop the call's own commit from being recorded (issue #112).
            entry.old == entry.new || OWN_MOVES.iter().any(|own| entry.text.starts_with(own))
        })
    } else {
        let since = before
            .ts
            .parse::<jiff::Timestamp>()
            .map_err(|e| Fault::BeforeStateRead(e.to_string()))?
            .as_second();
        own_by_time(repo, &earlier, &now, since).map_err(lost)?
    };
    Ok(if own {
        HeadMove::Own(earlier)
    } else {
        HeadMove::Existing(earlier)
    })
}

/// The time test, for a call HEAD's log shows nothing of: every commit since `earlier` (every
/// commit `now` reaches, for a first commit) has a committer time at or after `since`, `earlier`
/// being an ancestor of `now`; or `now` has such a time and `earlier`'s parents (an amend).
fn own_by_time(
    repo: &Path,
    earlier: &str,
    now: &str,
    since: i64,
) -> Result<bool, crate::shell::Error> {
    use crate::shell::{committer_times, is_ancestor, parents};
    let fresh = |times: Vec<i64>| !times.is_empty() && times.iter().all(|&t| t >= since);
    if earlier.is_empty() {
        return Ok(fresh(committer_times(repo, now)?));
    }
    if is_ancestor(repo, earlier, now)? {
        return Ok(fresh(committer_times(repo, &format!("{earlier}..{now}"))?));
    }
    Ok(fresh(committer_times(repo, &format!("{now}^!"))?)
        && parents(repo, now)? == parents(repo, earlier)?)
}

/// What HEAD's move during a shell call means for the comparison (research R3).
#[derive(Default)]
struct HeadPlan {
    /// HEAD moved to commits that already existed.
    head_moved: bool,
    /// HEAD moved by the call's own commits.
    own: bool,
    /// The commit before the call, when HEAD moved; empty when there was none.
    earlier: Option<String>,
    /// After the call's own commits, the files that differ from `earlier` (every file HEAD holds,
    /// for a first commit).
    extra: Vec<String>,
    /// Only files the before-state held are compared: the commit before the call is unreadable.
    held_only: bool,
}

/// The [`HeadPlan`] of a shell call; a commit before the call that cannot be read is one fault,
/// shown here.
fn head_plan(
    ctx: &mut Ctx,
    repo: &Path,
    before: &crate::shell::BeforeState,
) -> Result<HeadPlan, Fault> {
    // `cat-file --batch` answers "missing" for a gone commit without failing, so it is asked first.
    let readable = |earlier: &str| {
        if earlier.is_empty() {
            return Ok(());
        }
        match crate::shell::commit_readable(repo, earlier) {
            Ok(true) => Ok(()),
            Ok(false) => Err(Fault::EarlierCommit("the commit is missing".to_string())),
            Err(e) => Err(Fault::EarlierCommit(format!("{e:?}"))),
        }
    };
    let moved = head_move(repo, before);
    let existing = matches!(moved, Ok(HeadMove::Existing(_)));
    let plan = moved.and_then(|moved| match moved {
        HeadMove::Still => Ok(HeadPlan::default()),
        HeadMove::Existing(earlier) => readable(&earlier).map(|()| HeadPlan {
            head_moved: true,
            earlier: Some(earlier),
            ..HeadPlan::default()
        }),
        HeadMove::Own(earlier) => {
            readable(&earlier)?;
            let extra = if earlier.is_empty() {
                crate::shell::head_files(repo).map_err(|e| Fault::Git(format!("{e:?}")))?
            } else {
                crate::shell::changed_since(repo, &earlier)
                    .map_err(|e| Fault::EarlierCommit(format!("{e:?}")))?
            };
            Ok(HeadPlan {
                own: true,
                earlier: Some(earlier),
                extra,
                ..HeadPlan::default()
            })
        }
    });
    match plan {
        Err(fault @ Fault::EarlierCommit(_)) => {
            ctx.fault(Event::Tool.trail_name(), &fault);
            Ok(HeadPlan {
                held_only: true,
                head_moved: existing,
                ..HeadPlan::default()
            })
        }
        other => other,
    }
}

/// A `PostToolUse` run's clock and start, for its deadline (spec Edge Cases; K04).
struct Deadline<'a> {
    now: &'a mut dyn FnMut() -> std::time::Instant,
    start: std::time::Instant,
}

impl Deadline<'_> {
    /// Whether the deadline has been reached (spec Edge Cases; K04).
    fn reached(&mut self) -> bool {
        (self.now)().saturating_duration_since(self.start) >= POSTTOOL_DEADLINE
    }
}

/// One file to compare: its repository-relative path, its key and the path the key is built on.
type Candidate<'a> = (&'a str, String, String);

/// The candidates one shell call is examined on, and those beyond [`CANDIDATE_LIMIT`] that are
/// not examined (FR-011; T045).
struct Candidates<'a> {
    /// The candidates examined, at most [`CANDIDATE_LIMIT`] listed files.
    kept: Vec<Candidate<'a>>,
    /// The committed content of each file the before-state did not hold.
    baselines: std::collections::HashMap<&'a str, crate::shell::Committed>,
    /// Every candidate key before the limit, so a held file that was also a candidate is not added
    /// back by [`held_only`].
    listed_keys: std::collections::HashSet<String>,
    /// How many listed candidates were examined; the rest of [`CANDIDATE_LIMIT`] is for held files.
    examined: usize,
    /// Listed candidates beyond the limit, examined no further.
    unexamined: usize,
}

/// The files git lists for a call, before the candidate limit and deadline (FR-011).
fn listed_candidates<'a>(
    status: &'a crate::shell::Status,
    before: &crate::shell::BeforeState,
    held: &std::collections::HashMap<&str, &crate::shell::BeforeFile>,
    plan: &'a HeadPlan,
    keys_on: &Path,
) -> Vec<Candidate<'a>> {
    let mut seen = std::collections::HashSet::new();
    crate::shell::compared_paths(status)
        .into_iter()
        .chain(
            plan.extra
                .iter()
                .map(String::as_str)
                .filter(|rel| !crate::shell::in_hardcopy(rel)),
        )
        .filter(|rel| seen.insert(*rel))
        .map(|rel| {
            let full = crate::shell::shell_path(keys_on, rel);
            (rel, paths::file_key(&full), full)
        })
        .filter(|(_, key, _)| !before.left_out.contains(key))
        .filter(|(_, key, _)| !plan.held_only || held.contains_key(key.as_str()))
        .collect()
}

/// The files one shell call is compared on, one per key, and the committed content each file the
/// before-state did not hold compares with (research R3). They are the files git lists and, after
/// the call's own commits, those that differ from the commit before them, whose content is then
/// the baseline; after a move to existing commits the baseline is HEAD's, and a file whose content
/// the earlier commit holds was not touched by the call and is left out. A file left out of the
/// before-state by its cap is not recorded (spec FR-002).
fn shell_candidates<'a>(
    ctx: &mut Ctx,
    repo: &Path,
    keys_on: &Path,
    status: &'a crate::shell::Status,
    before: &crate::shell::BeforeState,
    plan: &'a HeadPlan,
    deadline: &mut Deadline<'_>,
) -> Result<Candidates<'a>, Fault> {
    let held: std::collections::HashMap<&str, &crate::shell::BeforeFile> = before
        .files
        .iter()
        .map(|f| (f.path_key.as_str(), f))
        .collect();
    let mut candidates = listed_candidates(status, before, &held, plan, keys_on);
    let listed_keys: std::collections::HashSet<String> =
        candidates.iter().map(|c| c.1.clone()).collect();
    let planned = candidates.len();
    let examined = planned.min(CANDIDATE_LIMIT);
    let unexamined = planned - examined;
    candidates.truncate(examined);
    let is_held = |c: &Candidate| held.contains_key(c.1.as_str());
    let unheld: Vec<&str> = candidates
        .iter()
        .filter(|c| !is_held(c))
        .map(|c| c.0)
        .collect();
    // The deadline guard for the committed-content batch below.
    if !unheld.is_empty() && deadline.reached() {
        return Ok(Candidates {
            kept: Vec::new(),
            baselines: std::collections::HashMap::new(),
            listed_keys,
            examined: 0,
            unexamined: planned,
        });
    }
    let in_head: std::collections::HashMap<&str, crate::shell::Committed> = unheld
        .iter()
        .copied()
        .zip(
            crate::shell::committed(repo, "HEAD", &unheld)
                .map_err(|e| Fault::Git(format!("{e:?}")))?,
        )
        .collect();
    let candidates = one_per_key(candidates, &in_head);
    let Some(earlier) = plan.earlier.as_deref().filter(|e| !e.is_empty()) else {
        // A first commit by the call compares every file it holds with nothing.
        let first_commit = plan.own;
        return Ok(Candidates {
            kept: candidates,
            baselines: if first_commit {
                std::collections::HashMap::new()
            } else {
                in_head
            },
            listed_keys,
            examined,
            unexamined,
        });
    };
    let at_earlier: std::collections::HashMap<&str, crate::shell::Committed> =
        match crate::shell::committed(repo, earlier, &unheld) {
            Ok(found) => unheld.iter().copied().zip(found).collect(),
            Err(e) => {
                ctx.fault(
                    Event::Tool.trail_name(),
                    &Fault::EarlierCommit(format!("{e:?}")),
                );
                let kept = candidates.into_iter().filter(|c| is_held(c)).collect();
                return Ok(Candidates {
                    kept,
                    baselines: std::collections::HashMap::new(),
                    listed_keys,
                    examined,
                    unexamined,
                });
            }
        };
    if plan.own {
        return Ok(Candidates {
            kept: candidates,
            baselines: at_earlier,
            listed_keys,
            examined,
            unexamined,
        });
    }
    let total = candidates.len();
    let mut kept = Vec::new();
    let mut stopped = 0;
    for (i, c) in candidates.into_iter().enumerate() {
        if !is_held(&c) && deadline.reached() {
            stopped = total - i;
            break;
        }
        if is_held(&c) || !untouched(&repo.join(c.0), at_earlier.get(c.0)) {
            kept.push(c);
        }
    }
    Ok(Candidates {
        kept,
        baselines: in_head,
        listed_keys,
        examined,
        unexamined: unexamined + stopped,
    })
}

/// Whether `file` holds what the earlier commit held there: the same lines, the same bytes when
/// either side is not text, or nothing at all.
fn untouched(file: &Path, earlier: Option<&crate::shell::Committed>) -> bool {
    use crate::shell::{Committed, Fingerprint, fingerprint_bytes, fingerprint_file, read_capped};
    match earlier {
        Some(Committed::NotCommitted) => matches!(fingerprint_file(file), Ok(Fingerprint::Missing)),
        Some(Committed::Content(bytes)) => match (fingerprint_bytes(bytes), fingerprint_file(file))
        {
            (Some(old), Ok(Fingerprint::Lines(new))) => old == new,
            _ => std::fs::File::open(file)
                .ok()
                .and_then(|f| read_capped(f).ok().flatten())
                .is_some_and(|now| now == *bytes),
        },
        _ => false,
    }
}

/// The files one shell call compares, and how many candidates it does not examine (FR-011).
fn shell_items(
    candidates: Candidates<'_>,
    before: &crate::shell::BeforeState,
    held: &std::collections::HashMap<&str, &crate::shell::BeforeFile>,
    root: &Path,
    redactions: usize,
    root_ok: bool,
) -> (Vec<ShellItem>, usize) {
    let mut after_unexamined = candidates.unexamined;
    let mut held_items = held_only(before, &candidates.listed_keys, redactions, root_ok);
    let remaining = CANDIDATE_LIMIT.saturating_sub(candidates.examined);
    if held_items.len() > remaining {
        after_unexamined += held_items.len() - remaining;
        held_items.truncate(remaining);
    }
    let mut items = listed_items(
        candidates.kept,
        held,
        &candidates.baselines,
        root,
        redactions,
    );
    items.extend(held_items);
    (items, after_unexamined)
}

/// The trail entry for one changed file, its path redacted as recorded (FR-002).
fn prepared_entry(
    base: &Entry,
    tool: &str,
    key: String,
    shown: Shown,
    redactions: usize,
    removed: Vec<String>,
    added: Vec<String>,
) -> Entry {
    let mut redactions = redactions;
    let path = match shown {
        Shown::Raw(full) => shown_path(&full, &mut redactions),
        Shown::Redacted(path) => path,
        Shown::Held(open, _) if Path::new(&open).exists() => shown_path(&open, &mut redactions),
        Shown::Held(_, stored) => {
            redactions += stored.matches("[REDACTED:").count();
            stored
        }
    };
    let mut entry = base.clone();
    entry.edit = Some(Edit {
        tool: tool.to_string(),
        path,
        path_key: key,
        removed,
        added,
    });
    entry.redactions = redactions;
    entry
}

/// Compares the files of one shell call with `before` and records each changed one.
fn record_shell(
    ctx: &mut Ctx,
    p: &Payload,
    session: &str,
    data: &Path,
    trail_dir: &Path,
    now: &mut dyn FnMut() -> std::time::Instant,
    before: &crate::shell::BeforeState,
) -> Result<(), Fault> {
    let start = now();
    let mut deadline = Deadline { now, start };
    let cwd = p.cwd.as_deref().unwrap_or_default();
    let root = call_repo(cwd, before).ok_or(Fault::RepoGone)?;
    let status = crate::shell::status(&root.root).map_err(|e| Fault::Git(format!("{e:?}")))?;
    let held: std::collections::HashMap<&str, &crate::shell::BeforeFile> = before
        .files
        .iter()
        .map(|f| (f.path_key.as_str(), f))
        .collect();
    let keys_on = key_root(before, &root);
    let root_ok = crate::shell::repo_root(&before.root).is_some_and(|r| r.key == before.repo_key);
    let plan = head_plan(ctx, &root.root, before)?;
    let candidates = shell_candidates(
        ctx,
        &root.root,
        &keys_on,
        &status,
        before,
        &plan,
        &mut deadline,
    )?;
    let base = base_entry(Event::Tool, p, session)?;
    let tool = p.tool_name.clone().unwrap_or_default();
    let trail = Trail::new(trail_dir.to_path_buf());
    let log = ErrLog::new(data.join("errors.log"));
    let mut last = None;
    let mut written = Ok(());
    let (mut recorded, mut path_only) = (0, 0);
    let (items, mut after_unexamined) = shell_items(
        candidates,
        before,
        &held,
        &root.root,
        base.redactions,
        root_ok,
    );
    let item_count = items.len();
    let pre_call = state::session_entries(trail_dir, session);
    let mut noticed: Vec<NoticeFile> = Vec::new();
    let mut written_bytes: usize = 0;
    for (examined_so_far, (key, file, shown, redactions, baseline)) in items.into_iter().enumerate()
    {
        if deadline.reached() {
            after_unexamined += item_count - examined_so_far;
            break;
        }
        let Some((removed, added, added_with_text)) = compared_lines(ctx, &file, baseline) else {
            continue;
        };
        let fingerprints = !removed.is_empty() || !added.is_empty();
        let count = removed.len() + added.len();
        let mut entry = prepared_entry(&base, &tool, key, shown, redactions, removed, added);
        let (path_only_entry, size) = budget_entry(&mut entry, count, recorded, written_bytes)?;
        // The notice sees only fingerprinted files and the trail before this call's entries (G10).
        if !path_only_entry
            && fingerprints
            && !added_with_text.is_empty()
            && let Some(file) = noticed_file(&pre_call, &entry, &added_with_text)
        {
            noticed.push(file);
        }
        match append_edit(&trail, &entry, &log) {
            Ok(by_path) => {
                written_bytes += size;
                if path_only_entry || by_path {
                    path_only += 1;
                } else if fingerprints {
                    recorded += 1;
                }
            }
            Err(e) => {
                written = Err(Fault::Write(e));
                break;
            }
        }
        last = Some(entry);
    }
    if written.is_ok() {
        written = write_shell_entry(
            &trail,
            &log,
            base,
            p,
            before,
            ShellCounts {
                path_only,
                head_moved: plan.head_moved,
                after_unexamined,
            },
        );
    }
    finish_notice(ctx, p, session, &trail, &log, &noticed, &mut written);
    // NOW.md follows what was written, even when a write failed partway (FR-004), in the
    // repository that was compared.
    if let Some(entry) = last
        && let Some(repo) = ledger::find_repo(&root.root)
    {
        update_ledger(ctx, Event::Tool, p, &entry, trail_dir, &Ledger::new(&repo));
    }
    written
}

/// One file's returning lines for a call's reversion notice (007 FR-010).
struct NoticeFile {
    path: String,
    path_key: String,
    lines: usize,
    removed_at: String,
    warned: Vec<String>,
}

/// One file's returning lines for the notice, or `None` when none qualify (007 FR-010).
fn noticed_file(
    pre_call: &[serde_json::Value],
    entry: &Entry,
    added_with_text: &[(String, Option<String>)],
) -> Option<NoticeFile> {
    let edit = entry.edit.as_ref()?;
    let mut standing = revert::standing_removals(pre_call, &edit.path, &edit.path_key);
    for fingerprint in revert::moved(pre_call, &edit.path, &edit.path_key) {
        standing.remove(&fingerprint);
    }
    let added: Vec<(String, &str)> = added_with_text
        .iter()
        .filter_map(|(fingerprint, text)| text.as_deref().map(|text| (fingerprint.clone(), text)))
        .collect();
    let returning = revert::returning(added, &standing);
    if returning.is_empty() {
        return None;
    }
    Some(NoticeFile {
        path: edit.path.clone(),
        path_key: edit.path_key.clone(),
        lines: returning.len(),
        removed_at: returning
            .iter()
            .map(|r| r.removed_at)
            .max()
            .expect("a returning line")
            .to_string(),
        warned: returning.iter().map(|r| r.fingerprint.clone()).collect(),
    })
}

/// Sets the notice and records its `guard` entries, folding a write error into `written`.
fn finish_notice(
    ctx: &mut Ctx,
    p: &Payload,
    session: &str,
    trail: &Trail,
    log: &ErrLog,
    noticed: &[NoticeFile],
    written: &mut Result<(), Fault>,
) {
    if noticed.is_empty() {
        return;
    }
    if let Err(e) = notice_shell(ctx, p, session, trail, log, noticed)
        && written.is_ok()
    {
        *written = Err(e);
    }
}

/// Sets the call's reversion notice and records one `guard` entry per file (007 FR-010; T058).
fn notice_shell(
    ctx: &mut Ctx,
    p: &Payload,
    session: &str,
    trail: &Trail,
    log: &ErrLog,
    noticed: &[NoticeFile],
) -> Result<(), Fault> {
    let now = time::now().map_err(Fault::Clock)?;
    let opening = revert::opening(&now, &jiff::tz::TimeZone::system());
    let lines: Vec<String> = noticed.iter().map(notice_line).collect();
    let (text, listed) = if lines.len() == 1 {
        (format!("{opening} {}", lines[0]), 1)
    } else {
        let mut listed = 0;
        for k in 1..=lines.len() {
            if notice_text(&opening, &lines, k).chars().count() <= NOTICE_CHARS {
                listed = k;
            } else {
                break;
            }
        }
        // The first line always fits; keep one listed if the cap somehow admits none.
        listed = listed.max(1);
        (notice_text(&opening, &lines, listed), listed)
    };
    ctx.context = Some(text);
    let raw_cwd = p.cwd.as_deref().unwrap_or_default();
    for file in &noticed[..listed] {
        let mut redactions = file.path.matches("[REDACTED:").count();
        let cwd = redacted_path(raw_cwd, &mut redactions);
        let entry = Entry {
            ts: time::now().map_err(Fault::Clock)?,
            event: Event::Guard.trail_name(),
            session: session.to_string(),
            cwd_key: paths::cwd_key(&paths::normalize(raw_cwd)),
            cwd,
            warning: Some(Warning {
                path: file.path.clone(),
                path_key: file.path_key.clone(),
                lines: file.lines,
                removed_at: file.removed_at.clone(),
                warned: file.warned.clone(),
            }),
            redactions,
            ..Entry::default()
        };
        trail.append_after_gap(&entry, log).map_err(Fault::Write)?;
    }
    Ok(())
}

/// One file's line in a shell reversion notice (007 FR-010).
fn notice_line(file: &NoticeFile) -> String {
    let path: String = file.path.chars().take(300).collect();
    let noun = if file.lines == 1 { "line" } else { "lines" };
    format!(
        "this shell call adds back {} {noun} that earlier edits in this session removed from {path}, last at {}.",
        file.lines,
        shown_time(&file.removed_at)
    )
}

/// Several files' notice: the opening on its own line, one line per listed file, and the closing
/// line counting the rest (007 FR-010; second review G03).
fn notice_text(opening: &str, lines: &[String], listed: usize) -> String {
    use std::fmt::Write as _;
    let mut text = String::new();
    text.push_str(opening);
    for line in &lines[..listed] {
        text.push('\n');
        text.push_str(line);
    }
    let unlisted = lines.len() - listed;
    if unlisted > 0 {
        let _ = write!(
            text,
            "\n(and {unlisted} more {})",
            if unlisted == 1 { "file" } else { "files" }
        );
    }
    text
}

/// A stored time as the warning and notice show it (004's format).
fn shown_time(ts: &str) -> String {
    crate::time::display_local(ts)
        .and_then(|t| t.get(..16).map(str::to_string))
        .unwrap_or_else(|| ts.to_string())
}

/// The lines a shell call removed and added, with the added lines' fingerprints and text.
type Compared = (Vec<String>, Vec<String>, Vec<(String, Option<String>)>);

/// The lines one shell call removed from and added to `file`, compared with `baseline`, and each
/// added line's text when it is UTF-8; `None` when it changed nothing. A file that cannot be
/// compared is recorded by path only, and a fault's reason is shown (spec Edge Cases, FR-006).
fn compared_lines(
    ctx: &mut Ctx,
    file: &Path,
    baseline: Result<Vec<String>, Option<Fault>>,
) -> Option<Compared> {
    use crate::shell::ComparedFile;
    let compared = baseline.and_then(|old| match crate::shell::compared_file(file) {
        Ok(ComparedFile::Lines(lines)) => {
            let new: Vec<String> = lines
                .iter()
                .map(|(fingerprint, _)| fingerprint.clone())
                .collect();
            let (removed, added) = revert::net(&old, &new);
            let added_with_text = lines
                .into_iter()
                .filter(|(fingerprint, _)| added.contains(fingerprint))
                .collect();
            Ok((removed, added, added_with_text))
        }
        Ok(ComparedFile::Missing) => {
            let (removed, added) = revert::net(&old, &[]);
            Ok((removed, added, Vec::new()))
        }
        // A file replaced by a folder is gone: every line removed.
        Ok(ComparedFile::NotText) if is_real_dir(file) => {
            let (removed, added) = revert::net(&old, &[]);
            Ok((removed, added, Vec::new()))
        }
        Ok(ComparedFile::NotText) => Err(None),
        Err(e) => Err(Some(Fault::EditedFileRead(e))),
    });
    match compared {
        Ok((removed, added, _)) if removed.is_empty() && added.is_empty() => None,
        Ok(lines) => Some(lines),
        Err(fault) => {
            if let Some(f) = fault {
                ctx.fault(Event::Tool.trail_name(), &f);
            }
            Some((Vec::new(), Vec::new(), Vec::new()))
        }
    }
}

/// The counts and note a `shell` entry carries (007 data model "Trail entries added").
#[derive(Clone, Copy)]
struct ShellCounts {
    path_only: usize,
    head_moved: bool,
    after_unexamined: usize,
}

/// Writes the call's `shell` entry when a count is above zero or HEAD moved to commits that
/// already existed (007 data model "Trail entries added").
fn write_shell_entry(
    trail: &Trail,
    log: &ErrLog,
    base: Entry,
    p: &Payload,
    before: &crate::shell::BeforeState,
    counts: ShellCounts,
) -> Result<(), Fault> {
    let ShellCounts {
        path_only,
        head_moved,
        after_unexamined,
    } = counts;
    let before_left_out = before.left_out_entries;
    if before_left_out == 0
        && path_only == 0
        && before.unreadable == 0
        && !head_moved
        && after_unexamined == 0
    {
        return Ok(());
    }
    let mut shell = base;
    shell.event = "shell";
    shell.tool_use_id = Some(crate::fingerprint::hex16(call_id(p)?.as_bytes()));
    shell.before_left_out = (before_left_out > 0).then_some(before_left_out);
    shell.after_unexamined = (after_unexamined > 0).then_some(after_unexamined);
    shell.path_only = (path_only > 0).then_some(path_only);
    shell.before_unreadable = (before.unreadable > 0).then_some(before.unreadable);
    shell.head_moved = head_moved.then_some(true);
    trail.append_after_gap(&shell, log).map_err(Fault::Write)
}

/// The serialized size of a trail entry's line, in bytes, without the newline (FR-013).
fn entry_size(entry: &Entry) -> Result<usize, Fault> {
    serde_json::to_string(entry)
        .map(|text| text.len())
        .map_err(|e| Fault::Write(e.into()))
}

/// Whether the entry is over the call's or its own entry budget, and the serialized size of what
/// is written (its fingerprints cleared when over) (FR-011, FR-013).
fn budget_entry(
    entry: &mut Entry,
    count: usize,
    recorded: usize,
    written_bytes: usize,
) -> Result<(bool, usize), Fault> {
    let fingerprints = count > 0;
    let over_cap = fingerprints && recorded >= crate::shell::CAP;
    let over_call = fingerprints && written_bytes >= PER_CALL_ENTRY_BYTES;
    let mut path_only = over_cap || over_call;
    let mut size = 0;
    if !path_only && fingerprints {
        if count > PER_FILE_FINGERPRINTS {
            path_only = true;
        } else {
            size = entry_size(entry)?;
            path_only = size > PER_FILE_ENTRY_BYTES;
        }
    }
    if path_only && fingerprints {
        if let Some(edit) = entry.edit.as_mut() {
            edit.removed.clear();
            edit.added.clear();
        }
        size = entry_size(entry)?;
    } else if size == 0 {
        size = entry_size(entry)?;
    }
    Ok((path_only, size))
}

/// Appends one shell edit entry to the trail; an entry the trail refuses as too large is written
/// again by path only (second review G05). Returns whether that happened.
fn append_edit(trail: &Trail, entry: &Entry, log: &ErrLog) -> io::Result<bool> {
    match trail.append_after_gap(entry, log) {
        Ok(()) => Ok(false),
        Err(e) if e.kind() == io::ErrorKind::InvalidData => {
            let mut by_path = entry.clone();
            if let Some(edit) = by_path.edit.as_mut() {
                edit.removed.clear();
                edit.added.clear();
            }
            trail.append_after_gap(&by_path, log)?;
            Ok(true)
        }
        Err(e) => Err(e),
    }
}

/// Whether `fault` during `event` lost a trail entry, logged so the gap reads as a turn end.
fn counts_lost(event: Event, fault: &Fault) -> bool {
    // The guard writes nothing without a warning, so only a failed warning entry is lost (004
    // analyze and review decisions); a payload fault or a panic adds no false turn end.
    if event == Event::Guard {
        return matches!(fault, Fault::Clock(_) | Fault::Write(_));
    }
    // A shell fault is not a lost event (007 FR-006).
    if event == Event::ShellBefore {
        return false;
    }
    fault.loses_event()
}

/// The error of the first trail file of `session` that exists but cannot be opened.
fn unreadable_trail(trail_dir: &Path, session: &str) -> Option<io::Error> {
    crate::show::session(trail_dir, session)?.unreadable()
}

/// Feature 003: records detected decisions and regenerates NOW.md. A failure is shown and
/// logged; the trail entry is already written.
fn update_ledger(
    ctx: &mut Ctx,
    event: Event,
    p: &Payload,
    entry: &Entry,
    trail_dir: &Path,
    led: &Ledger,
) {
    // A picked option that names something technical is the user's decision as it stands; any
    // other pick, such as "Continue", stays in the trail only (003 FR-001).
    let picked: Vec<NewEntry> = entry
        .answers
        .iter()
        .flatten()
        .filter(|a| a.picked && detect::is_picked_decision(&a.answer.text))
        .map(|a| {
            let text = crate::state::picked_choice(&a.answer.text, &a.question.text);
            NewEntry {
                kind: detect::Kind::Decision,
                status: detect::Status::Ratified,
                at: entry.ts.clone(),
                by: "user".to_string(),
                scope: detect::scope(&a.answer.text),
                why: None,
                change: false,
                text,
            }
        })
        .collect();
    let mut found: Vec<NewEntry> = Vec::new();
    let mut add = |text: &str, by: &str| {
        // Quoted text never counts in the assistant's, a side agent's or pasted text, and a
        // sentence naming a ledger id is skipped there, so a pasted DECISIONS.md states
        // nothing new (002 FR-003; 003 FR-001, 2026-12-29).
        let detected = if matches!(by, "assistant" | "side agent" | "pasted text") {
            detect::detect_reply(text)
        } else {
            detect::detect(text)
        };
        for mut d in detected {
            // Nothing a side agent's note or pasted text states is in force until the user
            // promotes it (003 FR-003).
            if matches!(by, "side agent" | "pasted text") {
                d.status = detect::Status::Proposed;
            }
            found.push(NewEntry::from_detected(d, &entry.ts, by));
        }
    };
    // One rule for every kind of prompt, shared with the working state (003 FR-001), read from
    // the entry's `read` object when it has one (003 FR-004).
    if let Some(t) = &entry.prompt
        && let Some(prompt) = crate::state::recorded_prompt(
            entry.read.as_ref().map(|r| crate::state::Read {
                by: r.by,
                text: r.text.as_deref(),
                truncated: r.truncated.unwrap_or(false),
                pasted: r.pasted.as_ref().map(|p| p.text.as_str()),
            }),
            &t.text,
            t.truncated,
        )
    {
        let by = if prompt.by_agent() {
            "side agent"
        } else {
            "user"
        };
        add(&prompt.text, by);
        // The user's own sentence is recorded first, so the same sentence pasted beside it adds
        // no second entry (003 FR-001, 2026-12-29).
        let pasted = crate::state::without_ledger_entries(&prompt.pasted);
        if !pasted.trim().is_empty() {
            add(&pasted, "pasted text");
        }
    }
    // Only the user's answer is captured from; the question is the model's text. Typed text is
    // handled like a prompt.
    for a in entry.answers.iter().flatten().filter(|a| !a.picked) {
        // A typed answer is split as a prompt is (003 FR-004, 2026-12-29).
        if let Some(answer) = crate::state::recorded_answer(&a.answer.text, a.answer.truncated) {
            add(&answer.text, "user");
            let pasted = crate::state::without_ledger_entries(&answer.pasted);
            if !pasted.trim().is_empty() {
                add(&pasted, "pasted text");
            }
        }
    }
    if event == Event::Stop {
        // Text between tool calls this turn, redacted like everything else that is stored.
        if let Some(path) = &p.transcript_path {
            // A missing transcript is normal; one that exists but cannot be read is a fault
            // (003 analyze decision).
            if let Err(e) = std::fs::File::open(path)
                && e.kind() != io::ErrorKind::NotFound
            {
                ctx.fault(event.trail_name(), &Fault::TranscriptRead(e));
            }
            for text in transcript::mid_turn_texts(Path::new(path), entry.message.is_some()) {
                add(&redact::redact(&text).text, "assistant");
            }
        }
        if let Some(t) = &entry.message {
            add(&t.text, "assistant");
        }
    }
    found.extend(picked);
    let name = event.trail_name();
    if !found.is_empty()
        && let Err(e) = led.record(&found)
    {
        ctx.fault(name, &Fault::Ledger(e));
        return;
    }
    // NOW.md from part of the trail would be wrong without saying so (003 analyze decision).
    if let Some(e) = unreadable_trail(trail_dir, &entry.session) {
        ctx.fault(name, &Fault::TrailRead(e));
        return;
    }
    let input = NowInput::from_trail(trail_dir, &entry.session, entry.ts.clone());
    if let Err(e) = led.write_now(&input) {
        ctx.fault(name, &Fault::Ledger(e));
    }
}

/// The working-state block for a session start, or `None` when nothing applies.
fn inject(
    ctx: &mut Ctx,
    data: &Path,
    trail_dir: &Path,
    session: &str,
    source: &str,
    entry: &Entry,
    folder: &str,
) -> Option<String> {
    let (feed, variant) = match source {
        "compact" => (session.to_string(), Variant::Compact),
        "resume" => (session.to_string(), Variant::Full),
        // A new session id: the state of the session that came before it in this folder.
        "clear" | "fork" => (
            state::previous_session(trail_dir, &entry.cwd_key, session)?,
            Variant::Full,
        ),
        _ => return None,
    };
    let entries = state::session_entries(trail_dir, &feed);
    let last = entries
        .last()
        .and_then(|e| e["ts"].as_str())
        .unwrap_or_default()
        .to_string();
    let snap = snapshot::read(&data.join("snapshot"), &entry.cwd_key).unwrap_or_else(|e| {
        snapshot_read_fault(ctx, Event::SessionStart, data, &entry.cwd_key, e);
        None
    });
    let (items, when) = match snap {
        // A file an earlier build saved gives way to the trail, which holds the same state by
        // the current rules; with no trail it is used without its hidden items.
        Some(s)
            if s.session == feed && s.written >= last && (!s.outdated() || entries.is_empty()) =>
        {
            let items = s.for_variant(variant).iter();
            (items.filter(|i| !i.hidden()).cloned().collect(), s.written)
        }
        // A session with nothing recorded gets no block, so the ledger is not read for it.
        _ if entries.is_empty() => (Vec::new(), last),
        _ => {
            let items = state::from_entries(&entries);
            (with_promoted(ctx, Event::SessionStart, folder, items), last)
        }
    };
    // Empty when the variant keeps none of the items, e.g. a compact start with only files.
    (!budget::select(&items, variant).is_empty())
        .then(|| budget::render(&items, &feed, &when, variant))
}

/// `items` with the promoted constraints of the ledger of `folder`'s repository (002 FR-003).
/// A ledger that cannot be read is shown and logged, and the items stay as they are.
fn with_promoted(ctx: &mut Ctx, event: Event, folder: &str, items: Vec<Item>) -> Vec<Item> {
    // An empty path would resolve to the current folder.
    if folder.trim().is_empty() {
        return items;
    }
    let Some(repo) = ledger::find_repo(Path::new(folder)) else {
        return items;
    };
    match Ledger::new(&repo).promoted() {
        Ok(promoted) => state::with_promoted(items, promoted),
        Err(e) => {
            ctx.fault(event.trail_name(), &Fault::LedgerRead(e));
            items
        }
    }
}

/// Shows and logs a snapshot read fault; only a corrupt snapshot is set aside as `.corrupt`, so a
/// file another process holds stays in place (analyze decision).
fn snapshot_read_fault(
    ctx: &mut Ctx,
    event: Event,
    data: &Path,
    cwd_key: &str,
    e: snapshot::ReadError,
) {
    let corrupt = e.is_corrupt();
    ctx.fault(event.trail_name(), &Fault::SnapshotRead(e.into_message()));
    if corrupt {
        let _ = snapshot::quarantine(&data.join("snapshot"), cwd_key);
    }
}

/// The saved constraints, options and in-flight files the compaction summary did not keep, when this session
/// has a snapshot.
fn dropped_items(
    ctx: &mut Ctx,
    data: &Path,
    session: &str,
    cwd_key: &str,
    summary: &str,
) -> Option<Vec<Dropped>> {
    match snapshot::read(&data.join("snapshot"), cwd_key) {
        Err(e) => {
            snapshot_read_fault(ctx, Event::PostCompact, data, cwd_key, e);
            None
        }
        Ok(Some(s)) if s.session == session => Some(
            kept::dropped(&s.saved(), summary)
                .into_iter()
                .map(|i| Dropped {
                    kind: i.kind.name().to_string(),
                    text: i.text,
                })
                .collect(),
        ),
        Ok(_) => None,
    }
}

/// Builds the session's items, saves the folder's snapshot and prepares the instruction block.
/// A failed save is shown and logged; the instruction block is still printed. `entry_failed`:
/// this event's own entry could not be recorded, so the trail may be unreadable too.
fn save_snapshot(
    ctx: &mut Ctx,
    data: &Path,
    trail_dir: &Path,
    session: &str,
    entry: &Entry,
    folder: &str,
    entry_failed: bool,
) {
    // An empty working state is written only over this session's own snapshot or none: a
    // compaction can still fail after PreCompact, and another session's state must survive it
    // (spec edge case, audit decisions).
    // A trail file that exists but cannot be read would leave the items partial: report it and
    // keep the snapshot as it is (analyze decision). A file just rotated away is not a fault.
    if let Some(e) = unreadable_trail(trail_dir, session) {
        ctx.fault(Event::PreCompact.trail_name(), &Fault::TrailRead(e));
        return;
    }
    let items = state::from_entries(&state::session_entries(trail_dir, session));
    // After an entry fault, no items may mean an unreadable trail: keep the snapshot as it is
    // (analyze decision).
    if entry_failed && items.is_empty() {
        return;
    }
    // Promoted constraints alone are a working state (002 Clarifications).
    let items = with_promoted(ctx, Event::PreCompact, folder, items);
    // A corrupt snapshot is set aside with a fault before it is replaced; one that cannot be read
    // at all is left alone and not written over that time (analyze decisions).
    let (existing, keep) = match snapshot::read(&data.join("snapshot"), &entry.cwd_key) {
        Ok(s) => (s, false),
        Err(e) => {
            let keep = !e.is_corrupt();
            snapshot_read_fault(ctx, Event::PreCompact, data, &entry.cwd_key, e);
            (None, keep)
        }
    };
    if items.is_empty() && existing.is_some_and(|s| s.session != session) {
        return;
    }
    let written = time::now().unwrap_or_default();
    let snap = Snapshot::new(session, &entry.cwd, &written, &items);
    if !keep && let Err(e) = snapshot::write(&data.join("snapshot"), &entry.cwd_key, &snap) {
        ctx.fault(Event::PreCompact.trail_name(), &Fault::SnapshotWrite(e));
    }
    let text = budget::instructions(&snap.saved());
    if !text.is_empty() {
        ctx.instructions = Some(text);
    }
}

/// Creates `<session>.<pid>.running` in the trail folder.
fn create_marker(dir: &Path, session: &str) -> io::Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let path = dir.join(format!("{session}.{}.running", std::process::id()));
    std::fs::File::create(&path)?;
    Ok(path)
}

/// Builds the trail entry for `event`, or `None` when the payload is not one Hardcopy records.
/// An entry with the fields every event has: time, event, session and folder.
fn base_entry(event: Event, p: &Payload, session: &str) -> Result<Entry, Fault> {
    let raw_cwd = required(p.cwd.as_ref(), "cwd")?;
    let mut redactions = 0;
    Ok(Entry {
        ts: time::now().map_err(Fault::Clock)?,
        event: event.trail_name(),
        session: session.to_string(),
        // The key hashes the unredacted folder so sessions in it stay linked.
        cwd_key: paths::cwd_key(&paths::normalize(raw_cwd)),
        cwd: redacted_path(raw_cwd, &mut redactions),
        redactions,
        ..Entry::default()
    })
}

fn build(event: Event, p: &Payload, session: &str) -> Result<Option<Entry>, Fault> {
    let mut entry = base_entry(event, p, session)?;
    let mut redactions = entry.redactions;
    match event {
        Event::SessionStart => {
            let raw = required(p.source.as_ref(), "source")?;
            entry.source = Some(known(raw, SOURCES, &mut redactions));
        }
        Event::Prompt => {
            let raw = required(p.prompt.as_ref(), "prompt")?;
            // Who wrote what is decided on the whole prompt, before redaction and the cut
            // (003 FR-004); the trail still stores the prompt as it arrived.
            entry.read = prompt_read(raw);
            entry.prompt = Some(store(raw, &mut redactions));
        }
        Event::Tool if p.tool_name.as_deref() == Some("AskUserQuestion") => {
            entry.event = "answer";
            entry.answers = Some(answers(p, &mut redactions)?);
        }
        Event::Tool => {
            let Some(edit) = edit(p, &mut redactions)? else {
                return Ok(None);
            };
            entry.edit = Some(edit);
        }
        Event::Stop => {
            // A turn can end without closing text, as a `claude -p --json-schema` run does on its
            // tool call; that is a turn end, not a malformed payload (001 FR-003).
            entry.message = p
                .last_assistant_message
                .as_ref()
                .map(|text| store(text, &mut redactions));
        }
        Event::PreCompact => {
            let raw = required(p.trigger.as_ref(), "trigger")?;
            entry.trigger = Some(known(raw, TRIGGERS, &mut redactions));
        }
        Event::PostCompact => {
            let raw = required(p.trigger.as_ref(), "trigger")?;
            entry.trigger = Some(known(raw, TRIGGERS, &mut redactions));
            let text = required(p.compact_summary.as_ref(), "compact_summary")?;
            entry.summary = Some(store(text, &mut redactions));
        }
        Event::Guard | Event::ShellBefore => return Ok(None),
    }
    entry.redactions = redactions;
    Ok(Some(entry))
}

/// The user's answers to an `AskUserQuestion` call, each stored and redacted with its question.
/// A missing answers map is a malformed payload, never an empty answer (constitution II).
fn answers(p: &Payload, redactions: &mut usize) -> Result<Vec<crate::trail::Answer>, Fault> {
    let pairs = p
        .tool_response
        .as_ref()
        .and_then(|r| r.answers.as_ref())
        .ok_or(Fault::Missing("tool_response.answers"))?;
    let offered = p.tool_input.as_ref().and_then(|i| i.questions.as_ref());
    Ok(pairs
        .iter()
        .map(|(q, a)| {
            let labels: Vec<&str> = offered
                .into_iter()
                .flatten()
                .filter(|o| o.question.as_deref() == Some(q.as_str()))
                .flat_map(|o| o.options.iter().flatten())
                .filter_map(|o| o.label.as_deref())
                .collect();
            crate::trail::Answer {
                question: store(q, redactions),
                answer: store(a, redactions),
                picked: is_pick(a, &labels),
            }
        })
        .collect())
}

/// Whether `answer` is one offered label, or several joined by commas (a multi-select answer).
/// One pass over the positions a label can start at, each tried once, so a long answer cannot
/// exhaust the stack or the hook's time.
fn is_pick(answer: &str, labels: &[&str]) -> bool {
    let text = answer.trim();
    if text.is_empty() {
        return false;
    }
    // reachable[i]: a run of labels and commas ends just before byte i.
    let mut reachable = vec![false; text.len() + 1];
    reachable[0] = true;
    for start in 0..text.len() {
        if !reachable[start] || !text.is_char_boundary(start) {
            continue;
        }
        for label in labels.iter().filter(|l| !l.is_empty()) {
            if !text[start..].starts_with(label) {
                continue;
            }
            let end = start + label.len();
            if end == text.len() {
                return true;
            }
            if let Some(more) = text[end..].strip_prefix(',') {
                // A space after the comma belongs to neither label.
                reachable[text.len() - more.trim_start().len()] = true;
            }
        }
    }
    false
}

/// The Edit or Write record: the path redacted as [`redacted_path`] does, its unredacted
/// [`paths::file_key`], and fingerprints of the removed and added lines. Fingerprints and the key
/// are generated, so they are never redacted.
fn edit(p: &Payload, redactions: &mut usize) -> Result<Option<Edit>, Fault> {
    let tool = required(p.tool_name.as_ref(), "tool_name")?;
    let input = p.tool_input.as_ref().ok_or(Fault::Missing("tool_input"))?;
    let raw_path = required(input.file_path.as_ref(), "tool_input.file_path")?;
    let path = redacted_path(raw_path, redactions);
    // A missing text field is a malformed payload, never an empty edit (constitution II).
    let lines = |s: Option<&String>, name| required(s, name).map(|t| fingerprint::lines(t));
    let (removed, added) = match tool.as_str() {
        "Edit" => (
            lines(input.old_string.as_ref(), "tool_input.old_string")?,
            lines(input.new_string.as_ref(), "tool_input.new_string")?,
        ),
        "Write" => (
            Vec::new(),
            lines(input.content.as_ref(), "tool_input.content")?,
        ),
        _ => return Ok(None), // the matcher sends only Edit and Write
    };
    Ok(Some(Edit {
        tool: tool.clone(),
        path,
        path_key: paths::file_key(raw_path),
        removed,
        added,
    }))
}

fn required<'a>(value: Option<&'a String>, name: &'static str) -> Result<&'a String, Fault> {
    value.ok_or(Fault::Missing(name))
}

/// The `SessionStart` sources and compaction triggers Claude Code documents.
const SOURCES: &[&str] = &["startup", "resume", "clear", "compact", "fork"];
const TRIGGERS: &[&str] = &["manual", "auto"];

/// A payload field with a fixed set of values: redacted, then kept, lowercased, only when it is
/// one of `allowed` in any case, otherwise stored as `other`, so payload text never reaches the
/// trail. A value stored as `other` adds no redaction count, since none of it is stored
/// (spec FR-005, analyze 2026-11-12).
fn known(raw: &str, allowed: &[&str], redactions: &mut usize) -> String {
    let redacted = redact::redact(raw);
    let lower = redacted.text.to_lowercase();
    if allowed.contains(&lower.as_str()) {
        *redactions += redacted.count;
        lower
    } else {
        "other".to_string()
    }
}

/// What may be read from the prompt as it arrived, with its author, when that differs from the
/// prompt as typed (003 FR-004).
///
/// Every prompt that opens with a delivered message's tag reads differently from its raw text,
/// so each of those carries one. Its text is redacted and cut like any stored text; those
/// redactions are not counted, because the entry counts the `prompt` text it also holds.
fn prompt_read(raw: &str) -> Option<crate::trail::PromptRead> {
    let read = crate::state::read_prompt(raw);
    let Some(prompt) = read else {
        return Some(crate::trail::PromptRead {
            by: "none",
            text: None,
            truncated: None,
            bytes: None,
            pasted: None,
        });
    };
    // A prompt that holds a tag of a paste but no paste, such as a stray closing tag at the
    // start of a line, is written with an empty `pasted` field, so a cut entry of it is never
    // taken for an earlier build's and read as nothing. Decided on the words that are stored,
    // because a mention's tags are escaped in the prompt as it arrived (003 FR-004,
    // 2026-12-29).
    let tagged = crate::state::holds_a_paste_tag(&prompt.text);
    if !prompt.by_agent() && prompt.text == raw && prompt.pasted.is_empty() && !tagged {
        return None; // the prompt as typed: the stored text says everything
    }
    let mut uncounted = 0;
    let text = store(&prompt.text, &mut uncounted);
    Some(crate::trail::PromptRead {
        by: if prompt.by_agent() {
            "side agent"
        } else {
            "user"
        },
        text: Some(text.text),
        truncated: Some(text.truncated),
        bytes: Some(text.bytes),
        // The text the user pasted, redacted and cut like any stored text (003 FR-004).
        pasted: (!prompt.pasted.is_empty() || tagged)
            .then(|| store(&prompt.pasted, &mut uncounted)),
    })
}

/// Redacts, then truncates, user or assistant text. `bytes` is the original size.
fn store(raw: &str, redactions: &mut usize) -> Text {
    let (redacted, map) = redact::redact_mapped(raw);
    *redactions += redacted.count;
    // N counts the original bytes not shown (spec FR-003, Decided behaviors): the cut maps back
    // through redaction.
    let (text, truncated) = truncate(&redacted.text, raw.len(), |head, tail| {
        map.to_original(tail, true) - map.to_original(head, false)
    });
    Text {
        text,
        truncated,
        bytes: raw.len(),
    }
}

/// Keeps the beginning and end of redacted `text` over [`MAX_TEXT`], joined by a marker, so the
/// whole result is at most [`MAX_TEXT`] with both cuts on character boundaries. The marker counts
/// the original bytes not shown: `removed(head, tail)` maps the cut `head..tail` back to the
/// original text, whose length `original` bounds that count.
fn truncate(
    text: &str,
    original: usize,
    removed: impl Fn(usize, usize) -> usize,
) -> (String, bool) {
    if text.len() <= MAX_TEXT {
        return (text.to_string(), false);
    }
    let marker = |n: usize| format!("\n[hardcopy: {n} bytes removed]\n");
    // A marker for the longer length has at least as many digits as the final one.
    let room = MAX_TEXT - marker(text.len().max(original)).len();
    let mut head = room / 2;
    while !text.is_char_boundary(head) {
        head -= 1;
    }
    let mut tail = text.len() - (room - head);
    while !text.is_char_boundary(tail) {
        tail += 1;
    }
    (
        format!(
            "{}{}{}",
            &text[..head],
            marker(removed(head, tail)),
            &text[tail..]
        ),
        true,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether a prompt holds a tag of a paste is decided on the words that are stored, not on
    /// the prompt as it arrived: in a mention the tags are escaped there (003 FR-004,
    /// 2026-12-29).
    #[test]
    fn a_mention_whose_words_hold_a_paste_tag_is_written_with_a_pasted_field() {
        let words = "Never push to `main`.\n&lt;/pasted_content id=\"b2\"&gt;";
        let raw = format!(
            "<wake reason=\"mention\" current-time=\"T\"><message trigger=\"true\" from=\"human\" trust=\"principal\" id=\"m1\">{words}</message></wake>"
        );
        let read = prompt_read(&raw).expect("a mention is always read apart");
        assert_eq!(read.by, "user");
        assert!(
            read.pasted.is_some(),
            "a cut entry of it would otherwise be taken for an earlier build's: {read:?}"
        );
    }

    #[test]
    fn an_edit_the_trail_refuses_as_too_large_is_written_again_by_path_only() {
        crate::test_sweep::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-append-edit-{}-{}",
            std::process::id(),
            crate::test_sweep::started()
        ));
        crate::test_sweep::mark(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("sandbox");
        let trail = Trail::with_cap(dir.join("trail"), 600);
        let log = ErrLog::new(dir.join("errors.log"));
        let entry = Entry {
            event: "tool",
            session: "s1".into(),
            edit: Some(Edit {
                tool: "Bash".into(),
                path: r"c:\r\a.txt".into(),
                path_key: "k".into(),
                removed: (0..100).map(|i| format!("{i:032x}")).collect(),
                added: Vec::new(),
            }),
            ..Entry::default()
        };
        assert!(
            matches!(append_edit(&trail, &entry, &log), Ok(true)),
            "the refused entry is reported as rewritten by path only"
        );
        let mut small = entry;
        if let Some(edit) = small.edit.as_mut() {
            edit.removed.truncate(1);
        }
        assert!(
            matches!(append_edit(&trail, &small, &log), Ok(false)),
            "an entry that fits is written as it is"
        );
        let text = std::fs::read_to_string(dir.join("trail").join("s1.jsonl")).unwrap_or_default();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "{text}");
        let written: serde_json::Value = serde_json::from_str(lines[0]).expect("json");
        assert_eq!(written["edit"]["path_key"], "k");
        assert_eq!(written["edit"]["removed"], serde_json::json!([]));
        assert_eq!(written["edit"]["added"], serde_json::json!([]));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn held(path: &str, key: &str) -> crate::shell::BeforeFile {
        crate::shell::BeforeFile {
            path: path.into(),
            open: String::new(),
            path_key: key.into(),
            lines: vec!["l".into()],
            fingerprinted: true,
        }
    }

    #[test]
    fn a_held_file_is_read_by_its_open_path_in_its_own_case() {
        // A lowercased path can miss a file on NTFS; a link is read as itself, not its target.
        let key = paths::file_key(r"c:\link\a.txt");
        let mut file = held(r"c:\real\a.txt", &key);
        file.open = r"C:\Link\A.txt".into();
        let mut state = holding(r"c:\real", vec![file]);
        state.root = r"c:\link".into();
        let items = held_only(&state, &std::collections::HashSet::new(), 0, true);
        assert_eq!(items[0].1, PathBuf::from(r"C:\Link\A.txt"));
        assert_eq!(items[0].4.as_ref().ok(), Some(&vec!["l".to_string()]));
    }

    #[test]
    fn a_held_file_redacted_only_in_its_resolved_form_is_read() {
        // A junction target or a long name behind a short one can hold what the redactor flags.
        let mut file = held(r"c:\[REDACTED:key]\a.txt", "k");
        file.open = r"C:\R\A.txt".into();
        let mut state = holding(r"c:\[REDACTED:key]", vec![file]);
        state.root = r"c:\r".into();
        let items = held_only(&state, &std::collections::HashSet::new(), 0, true);
        assert_eq!(items[0].4.as_ref().ok(), Some(&vec!["l".to_string()]));
        assert_eq!(items[0].3, 0);
    }

    #[test]
    fn a_marked_open_path_is_recorded_as_the_stored_path() {
        // The stored path is lowercased and resolved, as an Edit path is (FR-002).
        let mut file = held(r"c:\[REDACTED:key]\a.txt", "k");
        file.open = r"C:\[REDACTED:key]\A.txt".into();
        let state = holding(r"c:\[REDACTED:key]", vec![file]);
        let items = held_only(&state, &std::collections::HashSet::new(), 0, true);
        assert!(matches!(&items[0].2, Shown::Redacted(p) if p == r"c:\[REDACTED:key]\a.txt"));
    }

    #[test]
    fn a_relative_open_path_is_not_read() {
        // Stripping `\\?\` from a Volume-GUID path leaves a relative one.
        let mut file = held(r"volume{1}\a.txt", "k");
        file.open = r"Volume{1}\a.txt".into();
        let mut state = holding(r"volume{1}", vec![file]);
        state.root = r"volume{1}".into();
        let items = held_only(&state, &std::collections::HashSet::new(), 0, true);
        assert!(matches!(items[0].4, Err(Some(Fault::NotCompared(_)))));
    }

    fn holding(repo: &str, files: Vec<crate::shell::BeforeFile>) -> crate::shell::BeforeState {
        crate::shell::BeforeState {
            v: 1,
            ts: String::new(),
            repo: repo.into(),
            repo_key: String::new(),
            root: String::new(),
            files,
            unreadable: 0,
            left_out: Vec::new(),
            left_out_entries: 0,
            head: None,
            head_log: 0,
        }
    }

    #[test]
    fn trimming_a_large_before_state_serializes_a_bounded_number_of_times() {
        let files = (0..200)
            .map(|i| crate::shell::BeforeFile {
                path: format!("f{i}.txt"),
                open: String::new(),
                path_key: format!("k{i}"),
                lines: vec!["x".to_string()],
                fingerprinted: true,
            })
            .collect();
        let mut state = holding(r"c:\r", files);
        let calls = std::cell::Cell::new(0);
        let serialize = |state: &crate::shell::BeforeState| {
            calls.set(calls.get() + 1);
            let any = state.files.iter().any(|f| f.fingerprinted);
            let len = if any { BEFORE_STATE_BYTES + 1 } else { 1 };
            Ok(vec![0u8; len])
        };
        let json = trim_before_state_with(&mut state, serialize).expect("trim");
        assert_eq!(json.len(), 1);
        assert!(calls.get() <= 16, "{} serializations", calls.get());
        assert!(state.files.iter().all(|f| !f.fingerprinted));
    }

    #[test]
    fn a_held_path_resolved_through_a_link_is_read() {
        let key = paths::file_key(r"c:\link\a.txt");
        let state = holding(r"c:\real", vec![held(r"c:\real\a.txt", &key)]);
        let items = held_only(&state, &std::collections::HashSet::new(), 0, true);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].4.as_ref().ok(), Some(&vec!["l".to_string()]));
    }

    #[test]
    fn a_redacted_held_path_is_not_compared_and_counts_its_marker() {
        let state = holding(
            r"c:\[REDACTED:key]",
            vec![held(r"c:\[REDACTED:key]\a.txt", "k")],
        );
        let items = held_only(&state, &std::collections::HashSet::new(), 2, true);
        assert_eq!(items.len(), 1);
        assert!(matches!(items[0].4, Err(Some(Fault::NotCompared(_)))));
        assert_eq!(items[0].3, 3);
    }

    #[test]
    fn a_key_held_twice_gives_one_item() {
        let key = paths::file_key(r"c:\r\a.txt");
        let state = holding(
            r"c:\r",
            vec![held(r"c:\r\a.txt", &key), held(r"c:\r\a.txt", &key)],
        );
        assert_eq!(
            held_only(&state, &std::collections::HashSet::new(), 0, true).len(),
            1
        );
    }

    #[test]
    fn keys_follow_the_found_root_when_the_after_hook_gives_it_as_before() {
        // A stored root is trimmed, so a folder ending in a space keys on the found root.
        let found = crate::shell::Root {
            root: PathBuf::from(r"D:\work "),
            stored: String::new(),
            given: r"d:\work".into(),
            key: String::new(),
            redactions: 0,
        };
        let mut state = holding(r"d:\work", vec![]);
        state.root = r"d:\work".into();
        assert_eq!(key_root(&state, &found), PathBuf::from(r"D:\work "));
        state.root = r"d:\link".into();
        assert_eq!(key_root(&state, &found), PathBuf::from(r"d:\link"));
    }

    #[test]
    fn a_held_path_under_the_root_as_given_is_read() {
        // A file deleted before the call keeps its unresolved path, which can hold a short name.
        let key = paths::file_key(r"c:\users\runner~1\r\a.txt");
        let mut state = holding(
            r"c:\users\runneradmin\r",
            vec![held(r"c:\users\runner~1\r\a.txt", &key)],
        );
        state.root = r"c:\users\runner~1\r".into();
        let items = held_only(&state, &std::collections::HashSet::new(), 0, true);
        assert_eq!(items[0].4.as_ref().ok(), Some(&vec!["l".to_string()]));
    }

    #[test]
    fn a_held_path_outside_the_repository_is_not_read() {
        // A held link's stored path is its resolved target, which can lie outside (FR-003); a
        // sibling folder whose name starts with the root's is outside too.
        let state = holding(
            r"c:\r",
            vec![
                held(r"c:\elsewhere\a.txt", &paths::file_key(r"c:\r\link.txt")),
                held(r"c:\r2\a.txt", &paths::file_key(r"c:\r\other.txt")),
            ],
        );
        let mut state = state;
        state.root = r"c:\users\runner~1\r".into();
        let items = held_only(&state, &std::collections::HashSet::new(), 0, true);
        assert_eq!(items.len(), 2);
        assert!(matches!(items[0].4, Err(Some(Fault::NotCompared(_)))));
        assert!(matches!(items[1].4, Err(Some(Fault::NotCompared(_)))));
    }

    #[test]
    fn is_pick_handles_many_parts_and_nested_labels_quickly() {
        // A recursive match overflowed the stack on 10,000 parts, and nested labels with a
        // failing tail took about 17 seconds.
        let many = vec!["a"; 10_000].join(",");
        assert!(is_pick(&many, &["a"]));
        let tail = format!("{},b", vec!["a"; 34].join(","));
        let started = std::time::Instant::now();
        assert!(!is_pick(&tail, &["a", "a,a", "a,a,a"]));
        assert!(started.elapsed().as_secs() < 1, "{:?}", started.elapsed());
        // The cases that already worked.
        assert!(is_pick("Yes, but", &["Yes", "Yes, but"]));
        assert!(is_pick(
            "(1) Shell edits, (2) Task notes",
            &["(1) Shell edits", "(2) Task notes"]
        ));
        assert!(!is_pick("Yes please", &["Yes"]));
        assert!(!is_pick("", &[""]));
    }

    #[test]
    fn in_the_guard_only_a_failed_warning_entry_counts_as_lost() {
        let io = || io::Error::other("x");
        assert!(counts_lost(Event::Guard, &Fault::Write(io())));
        let clock = jiff::Timestamp::new(i64::MAX, 0).expect_err("out of range");
        assert!(counts_lost(Event::Guard, &Fault::Clock(clock)));
        assert!(!counts_lost(Event::Guard, &Fault::Panic));
        assert!(!counts_lost(Event::Guard, &Fault::NoDataDir));
        assert!(counts_lost(Event::Tool, &Fault::Panic));
        // A shell fault is not a lost event (007 FR-006).
        assert!(!counts_lost(
            Event::ShellBefore,
            &Fault::Missing("tool_use_id")
        ));
        assert!(!counts_lost(Event::ShellBefore, &Fault::Panic));
    }

    #[test]
    fn only_faults_that_stop_the_entry_count_as_lost() {
        let io = || io::Error::other("x");
        assert!(Fault::Write(io()).loses_event());
        assert!(Fault::Missing("cwd").loses_event());
        assert!(Fault::Panic.loses_event());
        assert!(!Fault::SnapshotRead("x".into()).loses_event());
        assert!(!Fault::SnapshotWrite(io()).loses_event());
        assert!(!Fault::Ledger(io()).loses_event());
        assert!(!Fault::TrailRead(io()).loses_event());
        // 004 spec audit: the edited file is read beside a recorded or unrecorded guard.
        assert!(!Fault::EditedFileRead(io()).loses_event());
        assert!(!Fault::TranscriptRead(io()).loses_event());
    }

    /// Spec FR-003 (analyze 2026-11-12): N in the truncation marker counts bytes of the original
    /// text not shown, not bytes of the redacted text.
    #[test]
    fn the_truncation_marker_counts_original_bytes_not_shown() {
        // Built at run time so the source holds no secret-shaped string (no_secrets.rs).
        let key = format!("AKIA{}", "IOSFODNN7EXAMPLE");
        // Secrets only in the middle, which is cut out; redaction shortens each (20 to 14 bytes).
        let middle = format!(" {key}").repeat(200);
        let raw = format!("{}{middle}{}", "a".repeat(MAX_TEXT), "b".repeat(MAX_TEXT));
        let mut n = 0;
        let t = store(&raw, &mut n);
        assert!(t.truncated);
        let start = t.text.find("\n[hardcopy: ").expect("marker");
        let end = t.text[start..]
            .find(" bytes removed]\n")
            .expect("marker end")
            + start;
        let removed: usize = t.text[start + "\n[hardcopy: ".len()..end]
            .parse()
            .expect("N");
        let shown = t.text.len() - (end + " bytes removed]\n".len() - start);
        // Nothing redacted is shown, so shown bytes are original bytes.
        assert!(
            !t.text.contains("[REDACTED:"),
            "{}",
            &t.text[start - 20..end + 20]
        );
        assert_eq!(removed, raw.len() - shown);
    }

    #[test]
    fn forward_slash_paths_stay_readable_and_match_backslash_paths() {
        let mut n = 0;
        // Split by "~~": the whole path reads as high entropy to the free-text scan (no_secrets.rs).
        let slash = "C:/Users/Alex/Documents/GitHub/~~WebApp~~2024/src/~~components/Header.tsx"
            .replace("~~", "");
        let slash = slash.as_str();
        let back = r"C:\Users\Alex\Documents\GitHub\WebApp2024\src\components\Header.tsx";
        assert_eq!(redacted_path(slash, &mut n), redacted_path(back, &mut n));
        assert_eq!(
            redacted_path(slash, &mut n),
            r"c:\users\alex\documents\github\webapp2024\src\components\header.tsx"
        );
        assert_eq!(n, 0);
    }

    #[test]
    fn a_secret_in_one_path_component_is_redacted_with_the_documented_marker() {
        let mut n = 0;
        // Split by "~~" so no committed file holds a whole secret-shaped string (no_secrets.rs).
        let raw = r"C:\keys\AKIA~~IOSFODNN7~~EXAMPLE\notes.txt".replace("~~", "");
        let out = redacted_path(&raw, &mut n);
        assert_eq!(out, r"c:\keys\[REDACTED:aws]\notes.txt");
        assert_eq!(n, 1);
    }

    #[test]
    fn a_panic_inside_the_removal_guard_leaves_no_file() {
        crate::test_sweep::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-removal-{}-{}",
            std::process::id(),
            crate::test_sweep::started()
        ));
        crate::test_sweep::mark(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("sandbox");
        let file = dir.join("state.json");
        std::fs::write(&file, "{}").expect("write");
        let unwound = std::panic::catch_unwind(|| {
            let _guard = RemoveOnDrop(file.clone());
            panic!("recording failed");
        });
        assert!(unwound.is_err());
        assert!(!file.exists(), "the file outlived the panic");
    }

    #[test]
    fn a_panicking_handler_becomes_a_logged_fault() {
        crate::test_sweep::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-wrapper-{}-{}",
            std::process::id(),
            crate::test_sweep::started()
        ));
        crate::test_sweep::mark(&dir);
        // Windows reuses process ids: start from an empty folder.
        let _ = std::fs::remove_dir_all(&dir);
        let out = invoke(Event::Prompt, Some(dir.clone()), |_, ctx| {
            ctx.session = "s1".to_string();
            panic!("handler failed");
        })
        .expect("a message");
        let v: serde_json::Value = serde_json::from_str(&out).expect("one JSON object");
        let log = dir.join("errors.log");
        assert_eq!(
            v["systemMessage"],
            format!(
                "Hardcopy could not record prompt: internal error. Details in {}.",
                log.display()
            )
        );
        let text = std::fs::read_to_string(&log).expect("logged");
        assert!(
            text.contains(r#""session":"s1""#) && text.contains("internal error"),
            "{text}"
        );
    }

    /// Unredacted text: the count is the cut's length.
    fn plain(text: &str) -> (String, bool) {
        truncate(text, text.len(), |head, tail| tail - head)
    }

    #[test]
    fn short_text_is_kept_whole() {
        assert_eq!(plain("abc"), ("abc".to_string(), false));
        let exact = "a".repeat(MAX_TEXT);
        assert_eq!(plain(&exact), (exact.clone(), false));
    }

    #[test]
    fn long_text_fits_the_limit_on_char_boundaries() {
        for extra in [1, 2, 3, 1000, 100_000] {
            let text = "😀".repeat((MAX_TEXT + extra) / 4 + 1);
            let (out, truncated) = plain(&text);
            assert!(truncated);
            assert!(out.len() <= MAX_TEXT, "{} bytes", out.len());
            assert!(out.starts_with('😀') && out.ends_with('😀'));
        }
    }

    fn git(dir: &Path, args: &[&str]) {
        let ok = std::process::Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .status();
        assert!(ok.is_ok_and(|s| s.success()), "git {args:?}");
    }

    /// A repository of four committed files, ready to modify.
    fn shell_repo(dir: &Path, hooks: &Path) {
        std::fs::create_dir_all(dir).expect("repo folder");
        git(dir, &["init", "-q"]);
        for name in ["a.txt", "b.txt", "c.txt", "d.txt"] {
            std::fs::write(dir.join(name), "base\n").expect("write");
        }
        git(dir, &["add", "."]);
        let hooks = format!("core.hooksPath={}", hooks.display());
        git(
            dir,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "-c",
                "commit.gpgsign=false",
                "-c",
                &hooks,
                "commit",
                "-q",
                "-m",
                "first",
            ],
        );
    }

    #[test]
    fn the_deadline_stops_examining_files_and_counts_the_rest() {
        use crate::shell::BeforeState;
        crate::test_sweep::sweep_old_sandboxes();
        let home = std::env::temp_dir().join(format!(
            "hardcopy-deadline-{}-{}",
            std::process::id(),
            crate::test_sweep::started()
        ));
        crate::test_sweep::mark(&home);
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).expect("sandbox");
        let repo = home.join("repo");
        let hooks = home.join("no-hooks");
        std::fs::create_dir_all(&hooks).expect("hooks");
        shell_repo(&repo, &hooks);

        let session = "s1";
        let id = "call-1";
        let data = home.join("data");
        let shell = data.join("shell");
        std::fs::create_dir_all(&shell).expect("shell folder");
        let mut ctx = Ctx {
            data: Some(data.clone()),
            session: session.to_string(),
            marker: None,
            messages: Vec::new(),
            context: None,
            instructions: None,
            shell: true,
            output_event: None,
        };
        let cwd = repo.display().to_string();
        let root = crate::shell::repo_root(&cwd).expect("repository root");

        // Not clean before the call: every file holds "old"; the call makes it "new".
        for name in ["a.txt", "b.txt", "c.txt", "d.txt"] {
            std::fs::write(repo.join(name), "old\n").expect("write");
        }
        write_before_state(&ctx, root, session, id, &shell).expect("before-state");
        let state_path = shell.join(format!("{session}.{id}.json"));
        let before: BeforeState =
            serde_json::from_slice(&std::fs::read(&state_path).expect("read")).expect("json");
        for name in ["a.txt", "b.txt", "c.txt", "d.txt"] {
            std::fs::write(repo.join(name), "new\n").expect("write");
        }
        let p = crate::payload::Payload {
            session_id: Some(session.to_string()),
            cwd: Some(cwd),
            tool_name: Some("Bash".to_string()),
            tool_use_id: Some(id.to_string()),
            ..crate::payload::Payload::default()
        };

        // The clock passes the first four calls and is past the eight-second deadline from the
        // fifth: examining stops partway, the rest are counted, and nothing is shown.
        let start = std::time::Instant::now();
        let mut calls = 0_u32;
        let mut clock = move || {
            let n = calls;
            calls += 1;
            if n < 4 {
                start
            } else {
                start + std::time::Duration::from_secs(8)
            }
        };
        let trail_dir = home.join("trail");
        record_shell(
            &mut ctx, &p, session, &data, &trail_dir, &mut clock, &before,
        )
        .expect("records");

        let text =
            std::fs::read_to_string(trail_dir.join(format!("{session}.jsonl"))).unwrap_or_default();
        let entries: Vec<serde_json::Value> = text
            .lines()
            .map(|line| serde_json::from_str(line).expect("json"))
            .collect();
        let edits: Vec<&serde_json::Value> =
            entries.iter().filter(|e| e["event"] == "tool").collect();
        let shell_entry: Vec<&serde_json::Value> =
            entries.iter().filter(|e| e["event"] == "shell").collect();
        assert!(
            edits.len() < 4,
            "the deadline did not stop examining: {} entries: {text}",
            edits.len()
        );
        assert!(!edits.is_empty(), "nothing was examined: {text}");
        assert_eq!(shell_entry.len(), 1, "{text}");
        assert_eq!(
            shell_entry[0]["after_unexamined"],
            4 - edits.len(),
            "{text}"
        );
        assert!(ctx.messages.is_empty(), "{:?}", ctx.messages);
        let _ = std::fs::remove_dir_all(&home);
    }

    /// A repository of `count` committed `gNNNN.txt` files, each `x` then `old`.
    fn candidate_repo(dir: &Path, hooks: &Path, count: usize) {
        std::fs::create_dir_all(dir).expect("repo folder");
        git(dir, &["init", "-q"]);
        for i in 0..count {
            std::fs::write(dir.join(format!("g{i:04}.txt")), "x\nold\n").expect("write");
        }
        git(dir, &["add", "."]);
        let hooks = format!("core.hooksPath={}", hooks.display());
        git(
            dir,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "-c",
                "commit.gpgsign=false",
                "-c",
                &hooks,
                "commit",
                "-q",
                "-m",
                "first",
            ],
        );
    }

    #[test]
    fn the_candidate_limit_examines_1000_and_counts_the_rest() {
        use crate::shell::BeforeState;
        crate::test_sweep::sweep_old_sandboxes();
        let home = std::env::temp_dir().join(format!(
            "hardcopy-candidates-{}-{}",
            std::process::id(),
            crate::test_sweep::started()
        ));
        crate::test_sweep::mark(&home);
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).expect("sandbox");
        let repo = home.join("repo");
        let hooks = home.join("no-hooks");
        std::fs::create_dir_all(&hooks).expect("hooks");
        let files = 1_002;
        candidate_repo(&repo, &hooks, files);

        let session = "s1";
        let id = "call-1";
        let data = home.join("data");
        let shell = data.join("shell");
        std::fs::create_dir_all(&shell).expect("shell folder");
        let mut ctx = Ctx {
            data: Some(data.clone()),
            session: session.to_string(),
            marker: None,
            messages: Vec::new(),
            context: None,
            instructions: None,
            shell: true,
            output_event: None,
        };
        let cwd = repo.display().to_string();
        let root = crate::shell::repo_root(&cwd).expect("repository root");
        write_before_state(&ctx, root, session, id, &shell).expect("before-state");
        let state_path = shell.join(format!("{session}.{id}.json"));
        let before: BeforeState =
            serde_json::from_slice(&std::fs::read(&state_path).expect("read")).expect("json");
        for i in 0..files {
            std::fs::write(repo.join(format!("g{i:04}.txt")), "x\nnew\n").expect("write");
        }
        let p = crate::payload::Payload {
            session_id: Some(session.to_string()),
            cwd: Some(cwd),
            tool_name: Some("Bash".to_string()),
            tool_use_id: Some(id.to_string()),
            ..crate::payload::Payload::default()
        };

        // A clock that never reaches the deadline: the candidate limit alone decides.
        let start = std::time::Instant::now();
        let mut clock = move || start;
        let trail_dir = home.join("trail");
        record_shell(
            &mut ctx, &p, session, &data, &trail_dir, &mut clock, &before,
        )
        .expect("records");

        let text =
            std::fs::read_to_string(trail_dir.join(format!("{session}.jsonl"))).unwrap_or_default();
        let entries: Vec<serde_json::Value> = text
            .lines()
            .map(|line| serde_json::from_str(line).expect("json"))
            .collect();
        let edits: Vec<&serde_json::Value> =
            entries.iter().filter(|e| e["event"] == "tool").collect();
        assert_eq!(edits.len(), 1_000, "{}", edits.len());
        // The first 500 examined changed files carry fingerprints; the next 500 are path-only.
        for e in &edits[..500] {
            assert!(!e["edit"]["removed"].as_array().expect("removed").is_empty());
            assert!(!e["edit"]["added"].as_array().expect("added").is_empty());
        }
        for e in &edits[500..] {
            assert!(e["edit"]["removed"].as_array().expect("removed").is_empty());
            assert!(e["edit"]["added"].as_array().expect("added").is_empty());
        }
        let shell_entry = entries
            .iter()
            .find(|e| e["event"] == "shell")
            .expect("a shell entry");
        assert_eq!(shell_entry["after_unexamined"], 2);
        assert_eq!(shell_entry["path_only"], 500);
        let _ = std::fs::remove_dir_all(&home);
    }
}
