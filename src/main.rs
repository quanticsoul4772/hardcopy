//! Argument dispatch to the hook subcommands and the user commands (contracts/cli.md).

use hardcopy::ledger::{self, Handoff, Ledger, NewEntry, NowInput};
use hardcopy::{detect, doctor, hook, paths, purge, redact, session, settings, show, state, time};
use std::io::IsTerminal;
use std::process::ExitCode;

const USAGE: &str = "usage: hardcopy <command>

commands:
  install                      add the hooks block to the Claude Code settings file
  uninstall                    remove the hooks block
  doctor [--fix]               check the setup; --fix repairs only the hooks block
  show [<session-id> [--json]] list sessions here, or print one session's trail
  purge --session <id> | --dir <path> | --older-than <days> | --all
                               delete recorded data for the given scope
  decide <text> [--why <text>] [--scope <a,b>]
                               record a decision in this repository's ledger
  promote <id>                 ratify a proposed decision, for example D-014
  now                          print this repository's NOW.md
  handoff [<phase> | --phase-from-env]
                               write a handoff block to NOW.md and print it; with
                               --phase-from-env the phase is read from HARDCOPY_PHASE
  share | unshare              track the ledger in git, or exclude it again
  --version                    print the version";

/// A parsed user command.
#[derive(Debug)]
enum Command {
    Install,
    Uninstall,
    Doctor {
        fix: bool,
    },
    Show {
        session: Option<String>,
        json: bool,
    },
    Purge(Scope),
    Decide {
        text: String,
        why: Option<String>,
        scope: Option<String>,
    },
    Promote(String),
    Now,
    Handoff(Option<String>),
    Share,
    Unshare,
}

#[derive(Debug)]
enum Scope {
    Session(String),
    Dir(String),
    /// Sessions with nothing recorded in this many days.
    OlderThan(u32),
    All,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(first) = args.first() else {
        return unknown();
    };
    if let Some(event) = hook::Event::from_subcommand(first) {
        hook::run(event);
        return ExitCode::SUCCESS;
    }
    if first == "--version" || first == "-V" {
        println!("hardcopy {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if !matches!(
        first.as_str(),
        "install"
            | "uninstall"
            | "doctor"
            | "show"
            | "purge"
            | "decide"
            | "promote"
            | "now"
            | "handoff"
            | "share"
            | "unshare"
    ) {
        return unknown();
    }
    match parse(first, &args[1..]) {
        Ok(command) => run(&command),
        Err(message) => {
            eprintln!("hardcopy: {message}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}

/// An unknown or missing subcommand: silent exit 0 when Claude Code pipes stdin, a usage error
/// only at a console.
fn unknown() -> ExitCode {
    let at_console = std::io::stdin().is_terminal();
    if at_console {
        eprintln!("{USAGE}");
    }
    ExitCode::from(unknown_code(at_console))
}

/// The exit code for an unknown subcommand: 2 at a console, 0 when stdin is piped.
const fn unknown_code(at_console: bool) -> u8 {
    if at_console { 2 } else { 0 }
}

fn parse(name: &str, rest: &[String]) -> Result<Command, String> {
    let rest: Vec<&str> = rest.iter().map(String::as_str).collect();
    match (name, rest.as_slice()) {
        ("install", []) => Ok(Command::Install),
        ("uninstall", []) => Ok(Command::Uninstall),
        ("doctor", []) => Ok(Command::Doctor { fix: false }),
        ("doctor", ["--fix"]) => Ok(Command::Doctor { fix: true }),
        ("show", []) => Ok(Command::Show {
            session: None,
            json: false,
        }),
        ("show", [id]) => Ok(Command::Show {
            session: Some(valid_session(id)?),
            json: false,
        }),
        ("show", [id, "--json"]) => Ok(Command::Show {
            session: Some(valid_session(id)?),
            json: true,
        }),
        ("purge", []) => Err(
            "purge needs a scope: --session <id>, --dir <path>, --older-than <days> or --all; \
             nothing was deleted"
                .to_string(),
        ),
        ("purge", ["--session", id]) => Ok(Command::Purge(Scope::Session(valid_session(id)?))),
        ("purge", ["--dir", path]) => Ok(Command::Purge(Scope::Dir((*path).to_string()))),
        ("purge", ["--older-than", days]) => match days.parse() {
            Ok(days) if days > 0 => Ok(Command::Purge(Scope::OlderThan(days))),
            _ => Err(
                "purge --older-than needs a whole number of days, 1 or more; nothing was deleted"
                    .to_string(),
            ),
        },
        ("purge", ["--all"]) => Ok(Command::Purge(Scope::All)),
        ("decide", rest) => parse_decide(rest),
        ("promote", [id]) if is_id(id) => Ok(Command::Promote((*id).to_string())),
        ("promote", _) => Err("promote needs one id such as D-014".to_string()),
        ("now", []) => Ok(Command::Now),
        ("handoff", []) => Ok(Command::Handoff(None)),
        // The plugin skill passes the phase this way: Windows PowerShell 5.1 drops double
        // quotes inside native arguments, an environment variable arrives exactly (spec 005).
        ("handoff", ["--phase-from-env"]) => match std::env::var("HARDCOPY_PHASE") {
            Ok(phase) => Ok(Command::Handoff(Some(phase))),
            Err(std::env::VarError::NotPresent) => Err(
                "handoff --phase-from-env: HARDCOPY_PHASE is not set; nothing was written"
                    .to_string(),
            ),
            Err(std::env::VarError::NotUnicode(_)) => Err(
                "handoff --phase-from-env: HARDCOPY_PHASE is not valid Unicode; nothing was \
                 written"
                    .to_string(),
            ),
        },
        ("handoff", [phase]) => Ok(Command::Handoff(Some((*phase).to_string()))),
        ("share", []) => Ok(Command::Share),
        ("unshare", []) => Ok(Command::Unshare),
        _ => Err(format!("bad arguments for {name}")),
    }
}

fn valid_session(id: &str) -> Result<String, String> {
    if session::is_valid(id) {
        Ok(id.to_string())
    } else {
        Err("a session id is 1 to 128 letters, digits, '_' or '-'".to_string())
    }
}

/// Runs a parsed user command.
fn run(command: &Command) -> ExitCode {
    match command {
        Command::Install => install(),
        Command::Show { session, json } => show_command(session.as_deref(), *json),
        Command::Purge(scope) => purge_command(scope),
        Command::Uninstall => uninstall(),
        Command::Doctor { fix } => doctor_command(*fix),
        Command::Decide { text, why, scope } => decide(text, why.as_deref(), scope.as_deref()),
        Command::Promote(id) => promote(id),
        Command::Now => now(),
        Command::Handoff(phase) => handoff(phase.as_deref()),
        Command::Share => share(true),
        Command::Unshare => share(false),
    }
}

fn trail_dir() -> Option<std::path::PathBuf> {
    let dir = paths::data_dir().map(|d| d.join("trail"));
    if dir.is_none() {
        eprintln!("hardcopy: USERPROFILE is not set, so the data folder is unknown");
    }
    dir
}

fn show_command(session: Option<&str>, json: bool) -> ExitCode {
    let Some(dir) = trail_dir() else {
        return ExitCode::FAILURE;
    };
    let Some(id) = session else {
        let (cwd, lines) = match show::list_in(&dir, std::env::current_dir()) {
            Ok(v) => v,
            Err(message) => {
                eprintln!("hardcopy: {message}");
                return ExitCode::FAILURE;
            }
        };
        if lines.is_empty() {
            println!("No recorded sessions started in {cwd}");
        }
        for line in lines {
            println!("{line}");
        }
        return ExitCode::SUCCESS;
    };
    let Some(s) = show::session(&dir, id) else {
        eprintln!("hardcopy: no trail for session {id}");
        return ExitCode::FAILURE;
    };
    if json {
        let (entries, skipped) = s.read();
        for (raw, _) in entries {
            println!("{raw}");
        }
        // stdout stays raw entries; the count goes to stderr (spec FR-010a).
        if skipped > 0 {
            let s = if skipped == 1 { "" } else { "s" };
            eprintln!("{skipped} invalid line{s} skipped");
        }
    } else {
        for line in show::print(&s) {
            println!("{line}");
        }
    }
    ExitCode::SUCCESS
}

fn purge_command(scope: &Scope) -> ExitCode {
    let Some(dir) = trail_dir() else {
        return ExitCode::FAILURE;
    };
    if let Scope::Session(id) = scope
        && show::session(&dir, id).is_none()
        && !purge::has_shell_files(&dir, id)
    {
        eprintln!("hardcopy: no trail or shell files for session {id}; nothing was deleted");
        return ExitCode::FAILURE;
    }
    let all = matches!(scope, Scope::All);
    let scope = match scope {
        Scope::Session(id) => purge::Scope::Session(id),
        Scope::Dir(path) => purge::Scope::Dir(path),
        Scope::OlderThan(days) => {
            let age = std::time::Duration::from_hours(24).saturating_mul(*days);
            // A time before the clock's range is before every file.
            let time = std::time::SystemTime::now().checked_sub(age);
            purge::Scope::Before(time.unwrap_or(std::time::UNIX_EPOCH))
        }
        Scope::All => purge::Scope::All,
    };
    let report = purge::purge(&dir, &scope);
    for (path, err) in &report.failed {
        eprintln!("hardcopy: could not delete {} ({err})", path.display());
    }
    let s = if report.deleted == 1 { "" } else { "s" };
    println!("Deleted {} file{s}.", report.deleted);
    if all {
        println!("Repository ledgers (<repo>/.hardcopy) are not touched.");
    }
    if report.failed.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The settings file and this binary's absolute path, or a message and exit 1.
fn settings_and_exe() -> Result<(std::path::PathBuf, String), ExitCode> {
    let Some(path) = paths::settings_path() else {
        eprintln!(
            "hardcopy: neither CLAUDE_CONFIG_DIR nor USERPROFILE is set; nothing was changed"
        );
        return Err(ExitCode::FAILURE);
    };
    match std::env::current_exe().and_then(registered_exe) {
        Ok(p) => Ok((path, p.display().to_string())),
        Err(e) => {
            eprintln!("hardcopy: cannot find this binary's path ({e}); nothing was changed");
            Err(ExitCode::FAILURE)
        }
    }
}

/// The path hooks should name. Run through Scoop's `apps\<app>\current` junction, the path is
/// kept as run, so hooks survive `scoop update` and `scoop cleanup` (spec 005 audit); otherwise
/// it is resolved.
fn registered_exe(raw: std::path::PathBuf) -> std::io::Result<std::path::PathBuf> {
    let through_current = raw.parent().is_some_and(|dir| {
        dir.file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case("current"))
            && std::fs::symlink_metadata(dir).is_ok_and(|m| m.file_type().is_symlink())
    });
    if through_current {
        Ok(dunce::simplified(&raw).to_path_buf())
    } else {
        dunce::canonicalize(raw)
    }
}

/// Prints why a settings edit changed nothing; the caller exits 1.
fn settings_error(shown: &std::path::Path, err: settings::Error) -> ExitCode {
    let shown = shown.display();
    match err {
        settings::Error::Settings(e) => eprintln!("hardcopy: {shown} {e}. Nothing was changed."),
        settings::Error::Changed => eprintln!(
            "hardcopy: {shown} changed twice while it was being edited. Nothing was changed; \
             run the command again."
        ),
        settings::Error::Io { path, source } => eprintln!(
            "hardcopy: cannot write {} ({source}). Nothing was changed.",
            path.display()
        ),
    }
    ExitCode::FAILURE
}

fn install() -> ExitCode {
    let (path, exe) = match settings_and_exe() {
        Ok(v) => v,
        Err(code) => return code,
    };
    let dropped = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(t.trim_start_matches('\u{feff}')).ok())
        .map(|v| settings::user_keys_in_hardcopy_groups(&v))
        .unwrap_or_default();
    match settings::install_file(&path, &exe) {
        Ok(settings::Outcome::Installed) => {
            println!("Installed Hardcopy's hooks in {}", path.display());
            if !dropped.is_empty() {
                println!("Dropped keys you added inside Hardcopy's own groups:");
                for key in &dropped {
                    println!("  {key}");
                }
            }
            ExitCode::SUCCESS
        }
        Ok(settings::Outcome::Current) => {
            println!("Hardcopy's hooks are already current in {}", path.display());
            ExitCode::SUCCESS
        }
        Err(e) => settings_error(&path, e),
    }
}

fn uninstall() -> ExitCode {
    let Some(path) = paths::settings_path() else {
        eprintln!(
            "hardcopy: neither CLAUDE_CONFIG_DIR nor USERPROFILE is set; nothing was changed"
        );
        return ExitCode::FAILURE;
    };
    let code = match settings::uninstall_file(&path) {
        Ok(true) => {
            println!("Removed Hardcopy's hooks from {}", path.display());
            ExitCode::SUCCESS
        }
        Ok(false) => {
            println!(
                "Hardcopy's hooks are not installed in {}; nothing was changed",
                path.display()
            );
            ExitCode::SUCCESS
        }
        Err(e) => settings_error(&path, e),
    };
    // Printed on a refusal too (spec FR-002, analyze 2026-11-12).
    if let Some(data) = paths::data_dir() {
        println!(
            "Recorded data stays in {}; delete it with: hardcopy purge --all",
            data.display()
        );
    }
    code
}

/// Exit 0 when healthy, 3 when problems remain, 1 when doctor or its repair cannot run.
fn doctor_command(fix: bool) -> ExitCode {
    let (path, exe) = match settings_and_exe() {
        Ok(v) => v,
        Err(code) => return code,
    };
    let inputs = match doctor::machine_inputs(path, exe) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("hardcopy: doctor cannot run: cannot read the current folder ({e})");
            return ExitCode::FAILURE;
        }
    };
    let report = doctor::check(&inputs);
    print!("{}", report.text());
    if !fix || !report.block_fixable {
        return ExitCode::from(report.exit_code());
    }
    if let Err(e) = settings::install_file(&inputs.user, &inputs.exe) {
        return settings_error(&inputs.user, e);
    }
    println!("fixed: Hardcopy's hooks block in {}", inputs.user.display());
    let after = doctor::check(&inputs);
    if after.has_problems() {
        println!("Problems that --fix cannot repair remain:");
        for (level, line) in &after.lines {
            if *level == doctor::Level::Problem {
                println!("problem: {line}");
            }
        }
    }
    ExitCode::from(after.exit_code())
}

/// A ledger id such as `D-014`.
fn is_id(id: &str) -> bool {
    id.strip_prefix("D-")
        .is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))
}

fn parse_decide(rest: &[&str]) -> Result<Command, String> {
    let (mut text, mut why, mut scope) = (None, None, None);
    let mut args = rest.iter();
    while let Some(a) = args.next() {
        match *a {
            "--why" => why = Some(args.next().ok_or("--why needs text")?.to_string()),
            "--scope" => scope = Some(args.next().ok_or("--scope needs a list")?.to_string()),
            flag if flag.starts_with("--") => return Err(format!("unknown flag {flag}")),
            t if text.is_none() => text = Some(t.to_string()),
            _ => return Err("decide takes one text argument; quote it".to_string()),
        }
    }
    let text = text
        .filter(|t| !t.trim().is_empty())
        .ok_or("decide needs the decision text")?;
    Ok(Command::Decide { text, why, scope })
}

/// The repository around the current folder and its ledger, or a message and exit 1.
fn repo_ledger() -> Result<(ledger::Repo, Ledger), ExitCode> {
    let cwd = std::env::current_dir().map_err(|e| {
        eprintln!("hardcopy: cannot read the current folder ({e})");
        ExitCode::FAILURE
    })?;
    ledger::find_repo(&cwd).map_or_else(
        || {
            eprintln!(
                "hardcopy: {} is not inside a git repository, so there is no ledger",
                cwd.display()
            );
            Err(ExitCode::FAILURE)
        },
        |repo| {
            let led = Ledger::new(&repo);
            Ok((repo, led))
        },
    )
}

/// NOW.md input from the repository's latest session: the trail modified most recently whose
/// first entry is in the repository root, matched by `cwd_key` so a path stored redacted is
/// found, or in a folder under it, matched by the stored path (003 analyze decision).
///
/// # Errors
/// A candidate session has a trail file that exists but cannot be read: its first entry is in
/// the repository, or its oldest file is the unreadable one so its folder cannot be known
/// (analyze decision). NOW.md is then left as it is.
fn now_input(repo: &ledger::Repo) -> std::io::Result<NowInput> {
    let at = time::now().unwrap_or_default();
    let none = || NowInput {
        at: at.clone(),
        session: "none".to_string(),
        next: None,
        files: Vec::new(),
    };
    let Some(trail) = paths::data_dir().map(|d| d.join("trail")) else {
        return Ok(none());
    };
    let root = paths::normalize(&repo.root.display().to_string());
    let root_key = paths::cwd_key(&root);
    let mut latest = None;
    for s in show::sessions(&trail) {
        let in_repo = s.first_cwd_key().as_deref() == Some(root_key.as_str())
            || s.first_cwd()
                .is_some_and(|c| c.starts_with(&format!("{root}\\")));
        if let Some(e) = s.unreadable() {
            let oldest_unreadable = s.files.first().is_some_and(|f| {
                std::fs::File::open(f).is_err_and(|e| e.kind() != std::io::ErrorKind::NotFound)
            });
            if in_repo || oldest_unreadable {
                return Err(e);
            }
        }
        if !in_repo {
            continue;
        }
        let modified = s
            .files
            .last()
            .and_then(|f| std::fs::metadata(f).ok()?.modified().ok());
        if let Some(m) = modified
            && latest.as_ref().is_none_or(|(t, _)| m > *t)
        {
            latest = Some((m, s.id));
        }
    }
    Ok(latest.map_or_else(none, |(_, session)| {
        NowInput::from_trail(&trail, &session, at.clone())
    }))
}

/// [`now_input`], or the refusal printed and exit 1 (003 analyze decision).
fn now_input_or_refuse(repo: &ledger::Repo) -> Result<NowInput, ExitCode> {
    now_input(repo).map_err(|e| {
        eprintln!("hardcopy: cannot read the trail ({e})");
        ExitCode::FAILURE
    })
}

fn ledger_failed(e: &std::io::Error) -> ExitCode {
    eprintln!("hardcopy: cannot write the ledger ({e})");
    ExitCode::FAILURE
}

fn decide(text: &str, why: Option<&str>, scope: Option<&str>) -> ExitCode {
    let (repo, led) = match repo_ledger() {
        Ok(v) => v,
        Err(code) => return code,
    };
    // Capped like detected entries (data-model "up to 300 characters", audit decision).
    let text = state::cap(&redact::redact(text.trim()).text);
    let found = detect::detect(&text);
    let kind = found.first().map_or(detect::Kind::Decision, |d| d.kind);
    // Without --why, the text's own reason clause (spec FR-008, audit decision).
    let own_why = detect::reason(&text);
    let scope = scope.map_or_else(
        || detect::scope(&text),
        |s| {
            // Everything written passes redaction (constitution VI), as one string first, so a
            // secret holding a comma is found (analyze decisions).
            redact::redact(s)
                .text
                .split(',')
                .map(str::trim)
                .filter(|v| !v.is_empty())
                .map(str::to_string)
                .collect()
        },
    );
    let entry = NewEntry {
        kind,
        status: detect::Status::Ratified,
        at: time::now().unwrap_or_default(),
        by: "developer".to_string(),
        text,
        why: why.map(|w| redact::redact(w).text).or(own_why),
        scope,
        change: false,
    };
    // Checked before writing, so a refusal changes nothing (analyze decision).
    let input = match now_input_or_refuse(&repo) {
        Ok(i) => i,
        Err(code) => return code,
    };
    // Compared as `record` stores it, and the entry in force named (003 analyze decision).
    let decision = entry.text.replace(['\r', '\n'], " ");
    match led.record(&[entry]) {
        Ok(ids) if ids.is_empty() => {
            let id = led
                .entries()
                .ok()
                .and_then(|all| {
                    all.into_iter()
                        .find(|e| e.decision == decision && e.status != ledger::Status::Superseded)
                })
                .map_or_else(String::new, |e| format!(" as D-{:03}", e.id));
            println!("This decision is already recorded{id}.");
        }
        Ok(ids) => println!("Recorded {}", ids.join(", ")),
        Err(e) => return ledger_failed(&e),
    }
    if let Err(e) = led.write_now(&input) {
        return ledger_failed(&e);
    }
    ExitCode::SUCCESS
}

fn promote(id: &str) -> ExitCode {
    let (repo, led) = match repo_ledger() {
        Ok(v) => v,
        Err(code) => return code,
    };
    // Checked before writing, so a refusal changes nothing (analyze decision).
    let input = match now_input_or_refuse(&repo) {
        Ok(i) => i,
        Err(code) => return code,
    };
    match led.promote(id) {
        Ok(()) => println!("Ratified {id}"),
        Err(ledger::LedgerError::Unknown(id)) => {
            eprintln!("hardcopy: no entry {id} in DECISIONS.md");
            return ExitCode::FAILURE;
        }
        Err(ledger::LedgerError::NotProposed(id)) => {
            eprintln!("hardcopy: {id} is not proposed");
            return ExitCode::FAILURE;
        }
        Err(ledger::LedgerError::Malformed(id)) => {
            eprintln!("hardcopy: {id} is not an id such as D-014");
            return ExitCode::from(2);
        }
        Err(ledger::LedgerError::Io(e)) => return ledger_failed(&e),
    }
    if let Err(e) = led.write_now(&input) {
        return ledger_failed(&e);
    }
    ExitCode::SUCCESS
}

fn now() -> ExitCode {
    let (repo, led) = match repo_ledger() {
        Ok(v) => v,
        Err(code) => return code,
    };
    let input = match now_input_or_refuse(&repo) {
        Ok(i) => i,
        Err(code) => return code,
    };
    match led.write_now(&input) {
        Ok(text) => {
            print!("{text}");
            ExitCode::SUCCESS
        }
        Err(e) => ledger_failed(&e),
    }
}

fn handoff(phase: Option<&str>) -> ExitCode {
    let (repo, led) = match repo_ledger() {
        Ok(v) => v,
        Err(code) => return code,
    };
    let input = match now_input_or_refuse(&repo) {
        Ok(i) => i,
        Err(code) => return code,
    };
    let entries = match led.entries() {
        Ok(e) => e,
        Err(e) => return ledger_failed(&e),
    };
    let list = |pick: &dyn Fn(&ledger::Entry) -> bool| {
        let lines: Vec<String> = entries
            .iter()
            .rev()
            .filter(|e| pick(e))
            .map(|e| format!("- {} (D-{:03})", e.decision, e.id))
            .collect();
        if lines.is_empty() {
            "- none".to_string()
        } else {
            lines.join("\n")
        }
    };
    // The same next task NOW.md shows: this session's, else the one it keeps (analyze decision).
    let next = input.next.clone().or_else(|| led.kept_next());
    let block = format!(
        "Next task: {}\nIn flight: {}\nOpen proposals:\n{}\nConstraints in force:\n{}",
        next.as_deref().unwrap_or("none recorded"),
        if input.files.is_empty() {
            "none".to_string()
        } else {
            input.files.join(", ")
        },
        list(&|e| e.status == ledger::Status::Proposed),
        list(&|e| e.kind == "constraint" && e.status == ledger::Status::Ratified),
    );
    let saved = Handoff::new_keeping_phase(
        led.handoff().as_ref(),
        input.at.clone(),
        phase.map(|p| redact::redact(p).text),
        redact::redact(&block).text,
    );
    if let Err(e) = led
        .save_handoff(&saved)
        .and_then(|()| led.write_now(&input).map(drop))
    {
        return ledger_failed(&e);
    }
    // The phase is stored apart from the block, because NOW.md shows it in its own section.
    if let Some(p) = &saved.phase {
        println!("Phase: {p}");
    }
    println!("{}", saved.block);
    ExitCode::SUCCESS
}

fn share(on: bool) -> ExitCode {
    let (repo, led) = match repo_ledger() {
        Ok(v) => v,
        Err(code) => return code,
    };
    let result = if on { led.share() } else { led.unshare() };
    if let Err(e) = result {
        return ledger_failed(&e);
    }
    let folder = repo.root.join(".hardcopy");
    if on {
        println!(
            "The ledger in {} is no longer excluded from git.",
            folder.display()
        );
    } else {
        println!(
            "The ledger in {} is excluded from git again.",
            folder.display()
        );
    }
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::unknown_code;

    #[test]
    fn an_unknown_subcommand_is_a_usage_error_only_at_a_console() {
        assert_eq!(unknown_code(true), 2);
        assert_eq!(unknown_code(false), 0);
    }
}
