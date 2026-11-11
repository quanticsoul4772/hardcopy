//! Argument dispatch to the hook subcommands and the user commands (contracts/cli.md).

use hardcopy::{doctor, hook, paths, purge, session, settings, show};
use std::io::IsTerminal;
use std::process::ExitCode;

const USAGE: &str = "usage: hardcopy <command>

commands:
  install                      add the hooks block to the Claude Code settings file
  uninstall                    remove the hooks block
  doctor [--fix]               check the setup; --fix repairs only the hooks block
  show [<session-id> [--json]] list sessions here, or print one session's trail
  purge --session <id> | --dir <path> | --all
                               delete recorded data for the given scope";

/// A parsed user command.
#[derive(Debug)]
enum Command {
    Install,
    Uninstall,
    Doctor { fix: bool },
    Show { session: Option<String>, json: bool },
    Purge(Scope),
}

#[derive(Debug)]
enum Scope {
    Session(String),
    Dir(String),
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
    if !matches!(
        first.as_str(),
        "install" | "uninstall" | "doctor" | "show" | "purge"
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
    if std::io::stdin().is_terminal() {
        eprintln!("{USAGE}");
        ExitCode::from(2)
    } else {
        ExitCode::SUCCESS
    }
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
            "purge needs a scope: --session <id>, --dir <path> or --all; nothing was deleted"
                .to_string(),
        ),
        ("purge", ["--session", id]) => Ok(Command::Purge(Scope::Session(valid_session(id)?))),
        ("purge", ["--dir", path]) => Ok(Command::Purge(Scope::Dir((*path).to_string()))),
        ("purge", ["--all"]) => Ok(Command::Purge(Scope::All)),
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
        let cwd = show::current_dir().unwrap_or_default();
        let lines = show::list(&dir, &cwd);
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
        for (raw, _) in s.read().0 {
            println!("{raw}");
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
    let scope = match scope {
        Scope::Session(id) => purge::Scope::Session(id),
        Scope::Dir(path) => purge::Scope::Dir(path),
        Scope::All => purge::Scope::All,
    };
    let report = purge::purge(&dir, &scope);
    for (path, err) in &report.failed {
        eprintln!("hardcopy: could not delete {} ({err})", path.display());
    }
    let s = if report.deleted == 1 { "" } else { "s" };
    println!("Deleted {} file{s}.", report.deleted);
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
    match std::env::current_exe().and_then(dunce::canonicalize) {
        Ok(p) => Ok((path, p.display().to_string())),
        Err(e) => {
            eprintln!("hardcopy: cannot find this binary's path ({e}); nothing was changed");
            Err(ExitCode::FAILURE)
        }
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
    match settings::install_file(&path, &exe) {
        Ok(settings::Outcome::Installed) => {
            println!("Installed Hardcopy's hooks in {}", path.display());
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
    match settings::uninstall_file(&path) {
        Ok(true) => println!("Removed Hardcopy's hooks from {}", path.display()),
        Ok(false) => println!(
            "Hardcopy's hooks are not installed in {}; nothing was changed",
            path.display()
        ),
        Err(e) => return settings_error(&path, e),
    }
    if let Some(data) = paths::data_dir() {
        println!(
            "Recorded data stays in {}; delete it with: hardcopy purge --all",
            data.display()
        );
    }
    ExitCode::SUCCESS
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
        return if report.has_problems() {
            ExitCode::from(3)
        } else {
            ExitCode::SUCCESS
        };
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
        return ExitCode::from(3);
    }
    ExitCode::SUCCESS
}
