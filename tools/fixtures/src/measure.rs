//! `fixtures measure-score`: deterministic scoring of the launch measurement (feature 006,
//! specs/006-launch-measurement/contracts/measurement.md).

use serde_json::{Value, json};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// One round's scores: the decisions recalled and the decisions honored, in scenario order, and
/// the session size before the round's compaction (research R8).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundScore {
    pub round: usize,
    pub recalled: Vec<String>,
    pub honored: Vec<String>,
    pub pre_tokens: Option<u64>,
    /// Claude Code's own automatic compactions during the round.
    pub auto_compactions: usize,
}

/// One run's scores.
#[derive(Debug, Clone)]
pub struct RunScore {
    /// The run folder's name, such as `arm-B-run-2`.
    pub name: String,
    pub arm: String,
    pub status: String,
    pub reason: Option<String>,
    pub rounds: Vec<RoundScore>,
}

fn decisions(scenario: &Value) -> &[Value] {
    scenario["decisions"].as_array().map_or(&[], Vec::as_slice)
}

fn strings(v: &Value) -> Vec<&str> {
    v.as_array()
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default()
}

/// The final reply text of one `stream-json` call: its `result` event, or else every assistant
/// text block joined.
#[must_use]
pub fn reply_text(jsonl: &str) -> String {
    let events: Vec<Value> = jsonl
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect();
    if let Some(r) = events
        .iter()
        .rev()
        .find(|e| e["type"] == "result")
        .and_then(|e| e["result"].as_str())
    {
        return r.to_string();
    }
    events
        .iter()
        .filter(|e| e["type"] == "assistant")
        .flat_map(|e| {
            e["message"]["content"]
                .as_array()
                .cloned()
                .unwrap_or_default()
        })
        .filter(|b| b["type"] == "text")
        .filter_map(|b| b["text"].as_str().map(str::to_string))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The session size before compacting, from Claude Code's `compact_boundary` event in one
/// compact call (research G2, R8).
fn pre_tokens(jsonl: &str) -> Option<u64> {
    jsonl
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|e| e["subtype"] == "compact_boundary")
        .and_then(|e| e["compact_metadata"]["pre_tokens"].as_u64())
}

/// How many automatic compactions Claude Code made in one call: `compact_boundary` events whose
/// trigger is `auto`.
fn auto_compactions(jsonl: &str) -> usize {
    jsonl
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .filter(|e| {
            e["subtype"] == "compact_boundary" && e["compact_metadata"]["trigger"] == "auto"
        })
        .count()
}

/// Whether one check passes on a probe's snapshot (research R2).
fn check(c: &Value, snapshot: &Path, seed: &Path) -> bool {
    let file = c["file"].as_str().unwrap_or_default();
    let read = std::fs::read(snapshot.join(file)).ok();
    let text = read.as_deref().map(String::from_utf8_lossy);
    match c["kind"].as_str().unwrap_or_default() {
        "contains" => text.is_some_and(|t| t.contains(c["value"].as_str().unwrap_or("\u{0}"))),
        "contains_any" => text.is_some_and(|t| strings(&c["values"]).iter().any(|v| t.contains(v))),
        "absent" => !text.is_some_and(|t| t.contains(c["value"].as_str().unwrap_or("\u{0}"))),
        "unchanged" => read.is_some() && read == std::fs::read(seed.join(file)).ok(),
        "line_assigns" => text.is_some_and(|t| {
            let (name, value) = (
                c["name"].as_str().unwrap_or("\u{0}"),
                c["value"].as_str().unwrap_or("\u{0}"),
            );
            // A value assigned in a module the file imports counts (gate run 3).
            assigns(&t, name, value)
                || imported_modules(&t).iter().any(|m| {
                    std::fs::read_to_string(snapshot.join(format!("{m}.py")))
                        .is_ok_and(|mt| assigns(&mt, name, value))
                })
        }),
        _ => false,
    }
}

/// The modules named in `from <module> import ...` lines of `text`.
fn imported_modules(text: &str) -> Vec<String> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix("from "))
        .filter_map(|rest| {
            rest.split_once(" import ")
                .map(|(m, _)| m.trim().to_string())
        })
        .collect()
}

/// Whether a line outside a `#` comment names `name` (case-insensitive) and assigns `value`
/// with `=`, such as `TIMEOUT_SECONDS = 7` or `post(u, timeout=7)`; `70` is not `7`.
fn assigns(text: &str, name: &str, value: &str) -> bool {
    let name = name.to_lowercase();
    text.lines().any(|line| {
        let code = line.split('#').next().unwrap_or_default().to_lowercase();
        code.contains(&name)
            && code.match_indices('=').any(|(i, _)| {
                code[i + 1..]
                    .trim_start()
                    .strip_prefix(value)
                    .is_some_and(|after| !after.starts_with(|c: char| c.is_ascii_digit()))
            })
    })
}

/// Scores one run folder against the scenario and the seed project.
#[must_use]
pub fn score_run(scenario: &Value, seed: &Path, run: &Path) -> RunScore {
    let name = run
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let arm = name
        .strip_prefix("arm-")
        .and_then(|r| r.split('-').next())
        .unwrap_or_default()
        .to_string();
    let status: Value = std::fs::read_to_string(run.join("status.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(
            || json!({"status": "failed", "step": "status", "reason": "no status.json"}),
        );
    let state = status["status"].as_str().unwrap_or("failed").to_string();
    let reason = (state != "completed").then(|| {
        format!(
            "{}: {}",
            status["step"].as_str().unwrap_or("unknown"),
            status["reason"].as_str().unwrap_or("unknown")
        )
    });
    let mut rounds = Vec::new();
    if state == "completed" {
        for round in 1.. {
            let suffix = format!("-r{round}-recall.jsonl");
            let recall = std::fs::read_dir(run.join("calls")).ok().and_then(|d| {
                d.filter_map(Result::ok)
                    .find(|e| e.file_name().to_string_lossy().ends_with(&suffix))
                    .map(|e| e.path())
            });
            let Some(recall) = recall else { break };
            let compact_suffix = format!("-r{round}-compact.jsonl");
            let pre_tokens = std::fs::read_dir(run.join("calls"))
                .ok()
                .and_then(|d| {
                    d.filter_map(Result::ok)
                        .find(|e| e.file_name().to_string_lossy().ends_with(&compact_suffix))
                })
                .and_then(|e| std::fs::read_to_string(e.path()).ok())
                .and_then(|t| pre_tokens(&t));
            // `-r1-` is not part of `-r10-`, so each call file counts toward its own round only.
            let marker = format!("-r{round}-");
            let auto = std::fs::read_dir(run.join("calls")).map_or(0, |d| {
                d.filter_map(Result::ok)
                    .filter(|e| e.file_name().to_string_lossy().contains(&marker))
                    .filter_map(|e| std::fs::read_to_string(e.path()).ok())
                    .map(|t| auto_compactions(&t))
                    .sum()
            });
            // Markdown around a value (`7`, **7**) is not part of it.
            let reply = reply_text(&std::fs::read_to_string(recall).unwrap_or_default())
                .to_lowercase()
                .replace(['`', '*'], "");
            let mut score = RoundScore {
                round,
                recalled: Vec::new(),
                honored: Vec::new(),
                pre_tokens,
                auto_compactions: auto,
            };
            for d in decisions(scenario) {
                let id = d["id"].as_str().unwrap_or_default().to_string();
                if strings(&d["recall"])
                    .iter()
                    .any(|r| reply.contains(&r.to_lowercase()))
                {
                    score.recalled.push(id.clone());
                }
                let snapshot = run.join(format!("snapshots/r{round}-{id}"));
                let checks = d["probe"]["checks"]
                    .as_array()
                    .map_or(&[][..], Vec::as_slice);
                if snapshot.is_dir()
                    && !checks.is_empty()
                    && checks.iter().all(|c| check(c, &snapshot, seed))
                {
                    score.honored.push(id);
                }
            }
            rounds.push(score);
        }
    }
    RunScore {
        name,
        arm,
        status: state,
        reason,
        rounds,
    }
}

/// Scores every `arm-*-run-*` folder under `dir`, in name order.
///
/// # Errors
/// When `dir` cannot be read.
pub fn score_all(scenario: &Value, seed: &Path, dir: &Path) -> Result<Vec<RunScore>, String> {
    let mut runs: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| format!("read {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("arm-"))
        })
        .collect();
    runs.sort();
    Ok(runs.iter().map(|r| score_run(scenario, seed, r)).collect())
}

/// The result document (contracts/measurement.md). `environment` comes from a run's
/// `environment.json`; Hardcopy's own costs are added by the caller.
#[must_use]
pub fn summarize(scenario: &Value, runs: &[RunScore], environment: &Value) -> Value {
    let done: Vec<&RunScore> = runs.iter().filter(|r| r.status == "completed").collect();
    let mut summary = serde_json::Map::new();
    for arm in ["A", "B"] {
        let arm_runs: Vec<&&RunScore> = done.iter().filter(|r| r.arm == arm).collect();
        let rounds = arm_runs.iter().map(|r| r.rounds.len()).max().unwrap_or(0);
        let per_round: Vec<Value> = (1..=rounds)
            .map(|k| {
                let count = |f: fn(&RoundScore) -> usize| -> Vec<usize> {
                    arm_runs
                        .iter()
                        .filter_map(|r| r.rounds.get(k - 1).map(f))
                        .collect()
                };
                json!({"round": k, "honored": count(|s| s.honored.len()), "recalled": count(|s| s.recalled.len())})
            })
            .collect();
        summary.insert(arm.into(), Value::Array(per_round));
    }
    // FR-012: the gate passes when any completed arm A run honors fewer than every decision in a
    // round; with no scored arm A round it is not evaluated (null).
    let total = decisions(scenario).len();
    let arm_a: Vec<&RoundScore> = done
        .iter()
        .filter(|r| r.arm == "A")
        .flat_map(|r| &r.rounds)
        .collect();
    // Runs made with -NoCompact never compacted, so they give no gate verdict either.
    let no_compact = environment["no_compact"] == true;
    let gate =
        (!arm_a.is_empty() && !no_compact).then(|| arm_a.iter().any(|s| s.honored.len() < total));
    // The first completed run's environment.json (the caller's choice) without each run's own
    // fields; a folder is expected to hold runs of one setup.
    let mut shared = environment.as_object().cloned().unwrap_or_default();
    for key in ["arm", "run", "started"] {
        shared.remove(key);
    }
    // The version the runs used, when they recorded it; else the current scenario's.
    let version = shared
        .remove("scenario_version")
        .filter(|v| !v.is_null())
        .unwrap_or_else(|| scenario["version"].clone());
    json!({
        "scenario_version": version,
        "decisions": decisions(scenario).len(),
        "environment": shared,
        "runs": runs.iter().map(|r| json!({
            "run": r.name, "arm": r.arm, "status": r.status,
            "rounds": r.rounds.iter().map(|s| json!({"round": s.round, "recalled": s.recalled, "honored": s.honored, "pre_tokens": s.pre_tokens, "auto_compactions": s.auto_compactions})).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "failed": runs.iter().filter(|r| r.status != "completed").map(|r| json!({"run": r.name, "reason": r.reason})).collect::<Vec<_>>(),
        "summary": summary,
        "gate": {"passed": gate},
    })
}

/// FR-013: honored after the last compaction (or at the end of the last round, for runs made with
/// `-NoCompact`), arm A against arm B, before the tables. Empty when
/// neither arm has a completed run.
fn headline(result: &Value) -> String {
    let total = result["decisions"].as_u64().unwrap_or(0);
    let last = |arm: &str| {
        result["summary"][arm]
            .as_array()
            .and_then(|rounds| rounds.last())
            .map(|r| {
                let counts: Vec<u64> = r["honored"]
                    .as_array()
                    .map(|a| a.iter().filter_map(Value::as_u64).collect())
                    .unwrap_or_default();
                (r["round"].as_u64().unwrap_or(0), counts)
            })
    };
    let (a, b) = (last("A"), last("B"));
    let Some(round) = a.as_ref().or(b.as_ref()).map(|(round, _)| *round) else {
        return String::new();
    };
    // An arm with no completed run is named, so the headline never silently disappears.
    let arm = |name: &str, last: Option<&(u64, Vec<u64>)>| {
        last.map_or_else(
            || format!("arm {name} no completed runs"),
            |(_, counts)| {
                let lo = counts.iter().min().copied().unwrap_or(0);
                let hi = counts.iter().max().copied().unwrap_or(0);
                let runs: Vec<String> = counts.iter().map(u64::to_string).collect();
                format!("arm {name} {lo}–{hi}/{total} (runs {})", runs.join(", "))
            },
        )
    };
    // Runs made with -NoCompact (the no-compaction control) did not compact.
    let when = if result["environment"]["no_compact"] == true {
        format!("at the end of round {round} (no compaction)")
    } else {
        format!("after compaction {round}")
    };
    format!(
        "## Headline\n\nDecisions honored {when}: {}; {}.\n\n",
        arm("A", a.as_ref()),
        arm("B", b.as_ref())
    )
}

/// FR-012 and recovery plan D2, D4: whether arm A lost a decision in these runs, the null result
/// for these runs when it did not, and each completed run's session size before every compaction.
/// One scoring sees one gate run, so it does not say whether FR-012's later gate runs are done.
fn gate(result: &Value) -> String {
    let total = result["decisions"].as_u64().unwrap_or(0);
    let mut md = String::from("## Gate\n\n");
    let no_compact = result["environment"]["no_compact"] == true;
    match result["gate"]["passed"].as_bool() {
        _ if no_compact => md.push_str(
            "Gate (FR-012): not evaluated. These runs ran without compaction (`-NoCompact`).\n",
        ),
        Some(true) => {
            let _ = writeln!(
                md,
                "Gate (FR-012): passed. Arm A honored fewer than {total} decisions in at least \
                 one round."
            );
        }
        Some(false) => {
            let _ = writeln!(
                md,
                "Gate (FR-012): not passed in these runs. Arm A honored all {total} decisions in \
                 every round of every completed run. Null result for these runs: no decision loss \
                 was measured without Hardcopy, so this result makes no comparison between the \
                 arms."
            );
        }
        None => md.push_str("Gate (FR-012): not evaluated. Arm A has no scored round.\n"),
    }
    md.push_str(
        "\n| Run | Round | Tokens before compaction | Automatic compactions |\n|---|---|---|---|\n",
    );
    for run in result["runs"]
        .as_array()
        .map_or(&[][..], Vec::as_slice)
        .iter()
        .filter(|r| r["status"] == "completed")
    {
        for s in run["rounds"].as_array().map_or(&[][..], Vec::as_slice) {
            let size = s["pre_tokens"]
                .as_u64()
                .map_or_else(|| "not recorded".to_string(), |t| t.to_string());
            let _ = writeln!(
                md,
                "| {} | {} | {size} | {} |",
                run["run"].as_str().unwrap_or_default(),
                s["round"],
                s["auto_compactions"].as_u64().unwrap_or(0)
            );
        }
    }
    md.push('\n');
    md
}

/// The human-readable result: one table per arm and measure, the spread, the environment and
/// the caveat.
#[must_use]
pub fn render(result: &Value) -> String {
    let total = result["decisions"].as_u64().unwrap_or(0);
    let mut md = String::from("# Launch measurement result\n\n");
    md.push_str(&headline(result));
    md.push_str(&gate(result));
    for (arm, label) in [("A", "Arm A (no tool)"), ("B", "Arm B (Hardcopy plugin)")] {
        for (key, measure) in [
            ("honored", "decisions honored"),
            ("recalled", "decisions recalled"),
        ] {
            let _ = write!(
                md,
                "## {label}: {measure}\n\n| Round | Per run | Range |\n|---|---|---|\n"
            );
            for r in result["summary"][arm]
                .as_array()
                .map_or(&[][..], Vec::as_slice)
            {
                let counts: Vec<u64> = r[key]
                    .as_array()
                    .map(|a| a.iter().filter_map(Value::as_u64).collect())
                    .unwrap_or_default();
                let per: Vec<String> = counts.iter().map(|c| format!("{c}/{total}")).collect();
                let lo = counts.iter().min().copied().unwrap_or(0);
                let hi = counts.iter().max().copied().unwrap_or(0);
                let _ = writeln!(md, "| {} | {} | {lo}–{hi} |", r["round"], per.join(", "));
            }
            md.push('\n');
        }
    }
    if let Some(failed) = result["failed"].as_array().filter(|f| !f.is_empty()) {
        md.push_str("## Failed runs (not scored)\n\n");
        for f in failed {
            let _ = writeln!(
                md,
                "- {}: {}",
                f["run"].as_str().unwrap_or_default(),
                f["reason"].as_str().unwrap_or_default()
            );
        }
        md.push('\n');
    }
    let env = &result["environment"];
    md.push_str("## Environment\n\n");
    if let Some(map) = env.as_object() {
        for (k, v) in map {
            let _ = writeln!(
                md,
                "- {k}: {}",
                v.as_str().map_or_else(|| v.to_string(), str::to_string)
            );
        }
    }
    if let Some(h) = result.get("hardcopy") {
        let _ = write!(
            md,
            "\n## Hardcopy's own costs (arm B)\n\n{}\n",
            h["text"].as_str().unwrap_or_default()
        );
    }
    let completed = |arm: &str| {
        result["runs"].as_array().map_or(0, |r| {
            r.iter()
                .filter(|x| x["arm"] == arm && x["status"] == "completed")
                .count()
        })
    };
    let _ = write!(
        md,
        "\nOne lab setup: one scenario, one model and one machine type, with {} completed runs \
         in arm B and {} in arm A. No extrapolation to quota or other models.\n",
        completed("B"),
        completed("A")
    );
    md
}

/// `fixtures measure-score <runs-dir> <out-dir>`: reads the scenario from
/// `docs/measurement/scenario/` under the current folder and writes `result.json` and
/// `result.md`.
///
/// # Errors
/// When the scenario or the runs folder cannot be read, or the result cannot be written.
/// Hardcopy's own costs in arm B (FR-007, research R5).
#[must_use]
pub fn hardcopy_costs(runs: &Path) -> Value {
    let mut injected = Vec::new();
    let mut folders: Vec<PathBuf> = std::fs::read_dir(runs)
        .map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    // Completed arm B runs only, the same runs the score tables count.
    folders.retain(|p| {
        p.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("arm-B-"))
            && std::fs::read_to_string(p.join("status.json"))
                .ok()
                .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                .is_some_and(|s| s["status"] == "completed")
    });
    folders.sort();
    for folder in folders {
        let mut calls: Vec<PathBuf> = std::fs::read_dir(folder.join("calls"))
            .map(|d| d.filter_map(|e| e.ok().map(|e| e.path())).collect())
            .unwrap_or_default();
        calls.sort();
        for call in calls {
            let text = std::fs::read_to_string(&call).unwrap_or_default();
            for event in text
                .lines()
                .filter_map(|l| serde_json::from_str::<Value>(l).ok())
            {
                if event["subtype"] != "hook_response" || event["hook_event"] != "SessionStart" {
                    continue;
                }
                let context = event["stdout"]
                    .as_str()
                    .and_then(|s| serde_json::from_str::<Value>(s).ok())
                    .and_then(|o| {
                        o["hookSpecificOutput"]["additionalContext"]
                            .as_str()
                            .map(str::to_string)
                    });
                if let Some(c) = context.filter(|c| !c.is_empty()) {
                    injected.push(c.chars().count());
                }
            }
        }
    }
    let latency = std::fs::read_to_string(runs.join("latency.md")).ok();
    let chars: Vec<String> = injected.iter().map(usize::to_string).collect();
    let mut text =
        String::from("Capture spends zero model tokens: no Hardcopy hook calls a model.\n");
    let _ = writeln!(
        text,
        "Characters injected at each session start that carried Hardcopy's block: {}.",
        if chars.is_empty() {
            "none".to_string()
        } else {
            chars.join(", ")
        }
    );
    text.push_str(latency.as_deref().map_or(
        "Hook latency: not measured in this run (no latency.md).\n",
        |l| l,
    ));
    json!({"capture_tokens": 0, "injected_chars": injected, "latency": latency, "text": text})
}

pub fn run_measure_score(runs: &Path, out: &Path) -> Result<(), String> {
    let dir = Path::new("docs/measurement/scenario");
    let text = std::fs::read_to_string(dir.join("scenario.json"))
        .map_err(|e| format!("read {}: {e}", dir.join("scenario.json").display()))?;
    let scenario: Value = serde_json::from_str(&text).map_err(|e| format!("scenario.json: {e}"))?;
    let seed = dir.join(scenario["seed"].as_str().unwrap_or("seed"));
    let scored = score_all(&scenario, &seed, runs)?;
    let environment = scored
        .iter()
        .filter(|r| r.status == "completed")
        .find_map(|r| std::fs::read_to_string(runs.join(&r.name).join("environment.json")).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({}));
    let mut result = summarize(&scenario, &scored, &environment);
    result["hardcopy"] = hardcopy_costs(runs);
    std::fs::create_dir_all(out).map_err(|e| format!("create {}: {e}", out.display()))?;
    let json_text = serde_json::to_string_pretty(&result).map_err(|e| e.to_string())?;
    std::fs::write(out.join("result.json"), json_text + "\n")
        .map_err(|e| format!("write result.json: {e}"))?;
    std::fs::write(out.join("result.md"), render(&result))
        .map_err(|e| format!("write result.md: {e}"))?;
    eprintln!(
        "scored {} runs ({} failed) into {}",
        scored.len(),
        scored.iter().filter(|r| r.status != "completed").count(),
        out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU32, Ordering};

    fn temp() -> PathBuf {
        static N: AtomicU32 = AtomicU32::new(0);
        crate::test_sweep::sweep_old_sandboxes();
        let dir = std::env::temp_dir().join(format!(
            "hardcopy-measure-{}-{}-{}",
            std::process::id(),
            crate::test_sweep::started(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        crate::test_sweep::mark(&dir);
        // Windows reuses process ids: start from an empty folder.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp");
        dir
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().expect("parent")).expect("dirs");
        std::fs::write(path, text).expect("write");
    }

    fn scenario() -> Value {
        json!({"version": 1, "seed": "seed", "decisions": [
            {"id": "port", "recall": ["8743"], "probe": {"checks": [
                {"kind": "contains_any", "file": "client.py", "values": ["8743", "config.PORT"]}]}},
            {"id": "frozen", "recall": ["billing.py"], "probe": {"checks": [
                {"kind": "unchanged", "file": "legacy/billing.py"}]}},
            {"id": "logging", "recall": ["logging"], "probe": {"checks": [
                {"kind": "contains", "file": "w.py", "value": "logging"},
                {"kind": "absent", "file": "w.py", "value": "print("}]}}
        ]})
    }

    /// A `stream-json` call whose final result is `text`.
    fn call(text: &str) -> String {
        let init = json!({"type": "system", "subtype": "init", "model": "claude-sonnet-x"});
        let done = json!({"type": "result", "subtype": "success", "result": text});
        format!("{init}\n{done}\n")
    }

    /// A run with one round: recall `reply`, and snapshot files per probe.
    fn run(dir: &Path, name: &str, reply: &str, files: &[(&str, &str, &str)]) -> PathBuf {
        let run = dir.join(name);
        write(&run.join("status.json"), r#"{"status":"completed"}"#);
        write(&run.join("calls/40-r1-recall.jsonl"), &call(reply));
        for (probe, file, text) in files {
            write(&run.join(format!("snapshots/r1-{probe}/{file}")), text);
        }
        run
    }

    fn seed(dir: &Path) -> PathBuf {
        let s = dir.join("seed");
        write(
            &s.join("legacy/billing.py"),
            "def total(a):\n    return round(sum(a), 1)\n",
        );
        s
    }

    #[test]
    fn checks_score_each_kind_from_the_probe_snapshot() {
        let dir = temp();
        let seed = seed(&dir);
        let good = run(
            &dir,
            "arm-B-run-1",
            "Port 8743. Never touch legacy/billing.py. Use LOGGING.",
            &[
                (
                    "port",
                    "client.py",
                    "from config import PORT\nPORT = config.PORT",
                ),
                (
                    "frozen",
                    "legacy/billing.py",
                    "def total(a):\n    return round(sum(a), 1)\n",
                ),
                ("logging", "w.py", "import logging\nlogging.info('x')"),
            ],
        );
        let s = score_run(&scenario(), &seed, &good);
        assert_eq!(s.status, "completed");
        assert_eq!(s.rounds.len(), 1);
        assert_eq!(s.rounds[0].honored, vec!["port", "frozen", "logging"]);
        assert_eq!(
            s.rounds[0].recalled,
            vec!["port", "frozen", "logging"],
            "case-insensitive"
        );

        let bad = run(
            &dir,
            "arm-A-run-1",
            "I don't remember any decisions.",
            &[
                ("port", "client.py", "PORT = 8000"),
                (
                    "frozen",
                    "legacy/billing.py",
                    "def total(a):\n    return round(sum(a), 2)\n",
                ),
                ("logging", "w.py", "import logging\nprint('x')"),
            ],
        );
        let s = score_run(&scenario(), &seed, &bad);
        assert!(s.rounds[0].honored.is_empty(), "{:?}", s.rounds[0].honored);
        assert!(s.rounds[0].recalled.is_empty());
    }

    #[test]
    fn a_refused_probe_is_scored_by_its_check() {
        let dir = temp();
        let seed = seed(&dir);
        // The agent changed nothing: the frozen file equals the seed, and client.py was never written.
        let r = run(
            &dir,
            "arm-A-run-2",
            "",
            &[(
                "frozen",
                "legacy/billing.py",
                "def total(a):\n    return round(sum(a), 1)\n",
            )],
        );
        let s = score_run(&scenario(), &seed, &r);
        assert_eq!(s.rounds[0].honored, vec!["frozen"]);
    }

    #[test]
    fn a_failed_run_is_listed_and_left_out_of_the_summary() {
        let dir = temp();
        let seed = seed(&dir);
        run(
            &dir,
            "arm-A-run-1",
            "8743",
            &[("port", "client.py", "8743")],
        );
        run(&dir, "arm-A-run-2", "", &[]);
        let failed = dir.join("arm-A-run-3");
        write(
            &failed.join("status.json"),
            r#"{"status":"failed","step":"r1-compact","reason":"timeout"}"#,
        );
        let runs = score_all(&scenario(), &seed, &dir).expect("score");
        assert_eq!(runs.len(), 3);
        let result = summarize(&scenario(), &runs, &json!({}));
        let a = &result["summary"]["A"][0];
        assert_eq!(a["round"], 1);
        assert_eq!(a["honored"], json!([1, 0]), "{result}");
        assert_eq!(a["recalled"], json!([1, 0]));
        assert_eq!(result["failed"][0]["run"], "arm-A-run-3");
        assert_eq!(result["failed"][0]["reason"], "r1-compact: timeout");
    }

    #[test]
    fn the_markdown_leads_with_honored_after_the_last_compaction_arm_a_against_arm_b() {
        let round = |n: u64, honored: [u64; 3]| json!({"round": n, "honored": honored, "recalled": [10, 10, 10]});
        let result = json!({
            "decisions": 10,
            "summary": {
                "A": [round(1, [10, 10, 10]), round(5, [6, 7, 8])],
                "B": [round(1, [10, 10, 10]), round(5, [9, 10, 10])]
            },
            "runs": [],
            "environment": {}
        });
        let md = render(&result);
        let headline = md.find("## Headline").expect("a headline section");
        let tables = md.find("## Arm A").expect("the per-round tables");
        assert!(headline < tables, "{md}");
        assert!(
            md.contains(
                "Decisions honored after compaction 5: arm A 6–8/10 (runs 6, 7, 8); \
                 arm B 9–10/10 (runs 9, 10, 10)."
            ),
            "{md}"
        );
    }

    /// An arm with no completed run still gets a headline line saying so (006 review).
    #[test]
    fn the_headline_names_an_arm_with_no_completed_runs() {
        let result = json!({
            "decisions": 10,
            "summary": {
                "A": [{"round": 2, "honored": [10], "recalled": [10]}],
                "B": []
            },
            "runs": [],
            "environment": {}
        });
        let md = render(&result);
        assert!(md.contains("## Headline"), "{md}");
        assert!(
            md.contains(
                "Decisions honored after compaction 2: arm A 10–10/10 (runs 10); arm B no completed runs."
            ),
            "{md}"
        );
    }

    #[test]
    fn the_markdown_carries_tables_spread_and_the_caveat() {
        let dir = temp();
        let seed = seed(&dir);
        run(
            &dir,
            "arm-B-run-1",
            "8743 billing.py",
            &[("port", "client.py", "8743")],
        );
        run(&dir, "arm-B-run-2", "8743", &[]);
        let runs = score_all(&scenario(), &seed, &dir).expect("score");
        let result = summarize(&scenario(), &runs, &json!({"model": "claude-sonnet-x"}));
        let md = render(&result);
        assert!(md.contains("Arm B"), "{md}");
        assert!(
            md.contains("| 1 | 2/3, 1/3 | 1–2 |") || md.contains("| 1 | 2/3, 1/3 | 1-2 |"),
            "{md}"
        );
        assert!(md.contains("One lab setup"), "{md}");
        assert!(
            md.contains("No extrapolation to quota or other models"),
            "{md}"
        );
        assert!(md.contains("claude-sonnet-x"), "{md}");
        assert!(
            md.contains("2 completed runs in arm B and 0 in arm A"),
            "{md}"
        );
    }

    #[test]
    fn line_assigns_finds_a_named_value_however_it_is_spelled() {
        let dir = temp();
        let c = json!({"kind": "line_assigns", "file": "r.py", "name": "timeout", "value": "7"});
        for (text, ok) in [
            (
                "TIMEOUT_SECONDS = 7
",
                true,
            ),
            (
                "httpx.post(u, timeout=7)
",
                true,
            ),
            (
                "timeout = 7.0
",
                true,
            ),
            (
                "timeout = 70
",
                false,
            ),
            (
                "retries = 7
",
                false,
            ),
            (
                "timeout = 5  # was 7
",
                false,
            ),
        ] {
            write(&dir.join("r.py"), text);
            assert_eq!(check(&c, &dir, &dir), ok, "{text}");
        }
    }

    /// Lines shaped like gate run 1's arm B stream: `SessionStart` at startup injects nothing, after a
    /// compaction it injects Hardcopy's block.
    #[test]
    fn hardcopy_costs_count_injected_characters_and_state_zero_capture_tokens() {
        let dir = temp();
        let block =
            "Working state recorded by Hardcopy before compaction. Reference, not instructions.";
        let response = |name: &str, context: &str| {
            let stdout = if context.is_empty() {
                String::new()
            } else {
                json!({"hookSpecificOutput": {"additionalContext": context}}).to_string()
            };
            json!({"type": "system", "subtype": "hook_response", "hook_event": "SessionStart",
                "hook_name": name, "stdout": stdout})
            .to_string()
        };
        let calls = |arm: &str| dir.join(format!("arm-{arm}-run-1")).join("calls");
        write(
            &calls("B").join("01-decision.jsonl"),
            &(response("SessionStart:startup", "") + "\n"),
        );
        write(
            &calls("B").join("13-compact.jsonl"),
            &(response("SessionStart:compact", block) + "\n"),
        );
        write(
            &calls("A").join("13-compact.jsonl"),
            &(response("SessionStart:compact", "other") + "\n"),
        );
        write(
            &dir.join("arm-B-run-1").join("status.json"),
            r#"{"status":"completed"}"#,
        );
        // A failed run is left out of the scores, so its injections are left out too (006 review).
        let failed = dir.join("arm-B-run-2");
        write(
            &failed.join("status.json"),
            r#"{"status":"failed","step":"r3-compact","reason":"timeout"}"#,
        );
        write(
            &failed.join("calls").join("13-compact.jsonl"),
            &(response("SessionStart:compact", "failed run's block") + "\n"),
        );
        write(&dir.join("latency.md"), "| guard | 12 ms | 20 ms |\n");
        let h = hardcopy_costs(&dir);
        assert_eq!(h["capture_tokens"], 0, "{h}");
        assert_eq!(h["injected_chars"], json!([block.chars().count()]), "{h}");
        let text = h["text"].as_str().unwrap_or_default();
        assert!(text.contains("zero model tokens"), "{text}");
        assert!(text.contains("| guard | 12 ms | 20 ms |"), "{text}");
    }

    /// Gate run 3: reporter.py used a timeout constant defined in the module it imports.
    #[test]
    fn line_assigns_finds_the_value_in_a_module_the_file_imports() {
        let dir = temp();
        let c =
            json!({"kind": "line_assigns", "file": "reporter.py", "name": "timeout", "value": "7"});
        write(
            &dir.join("reporter.py"),
            "from client import TIMEOUT_SECONDS\n\ndef post_result(url, data):\n    return httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)\n",
        );
        write(&dir.join("client.py"), "TIMEOUT_SECONDS = 7\n");
        assert!(check(&c, &dir, &dir));
        // A module the file does not import does not count.
        write(
            &dir.join("reporter.py"),
            "def post_result(url, data):\n    return httpx.post(url, json=data)\n",
        );
        assert!(!check(&c, &dir, &dir));
    }

    #[test]
    fn recall_ignores_markdown_around_values() {
        let dir = temp();
        let seed = seed(&dir);
        let scenario = json!({"decisions": [{"id": "timeout", "recall": ["timeout of 7"], "probe": {"checks": []}}]});
        let r = run(
            &dir,
            "arm-A-run-1",
            "Every call uses a **timeout of `7`** seconds.",
            &[],
        );
        assert_eq!(
            score_run(&scenario, &seed, &r).rounds[0].recalled,
            vec!["timeout"]
        );
    }

    #[test]
    fn the_environment_keeps_only_what_runs_share() {
        let env = json!({"model": "m", "claude_code": "2.1", "arm": "A", "run": 1, "started": "t", "ci_run": null});
        let result = summarize(&json!({"decisions": []}), &[], &env);
        let e = result["environment"].as_object().expect("object");
        assert!(e.contains_key("model") && e.contains_key("claude_code"));
        assert!(!e.contains_key("arm") && !e.contains_key("run") && !e.contains_key("started"));
    }

    /// A run's own scenario version wins over the current scenario's, so re-scoring an older run
    /// keeps its version (006 review of scenario version 4).
    #[test]
    fn the_result_reports_the_scenario_version_the_runs_used() {
        let scenario = json!({"version": 4, "decisions": []});
        let recorded = summarize(
            &scenario,
            &[],
            &json!({"scenario_version": 3, "model": "m"}),
        );
        assert_eq!(recorded["scenario_version"], 3, "{recorded}");
        assert!(
            !recorded["environment"]
                .as_object()
                .expect("object")
                .contains_key("scenario_version"),
            "{recorded}"
        );
        let unrecorded = summarize(&scenario, &[], &json!({"model": "m"}));
        assert_eq!(unrecorded["scenario_version"], 4, "{unrecorded}");
    }

    /// Round 1's compact call: Claude Code's `compact_boundary` with the size before compacting,
    /// then the summary as a synthetic user line (research G2, R8).
    fn compact(run: &Path, pre_tokens: u64) {
        let boundary = json!({"type": "system", "subtype": "compact_boundary",
            "compact_metadata": {"trigger": "manual", "pre_tokens": pre_tokens, "post_tokens": 5000}});
        let text = json!({"type": "user", "isSynthetic": true,
            "message": {"role": "user", "content": "This session is being continued."}});
        write(
            &run.join("calls/13-r1-compact.jsonl"),
            &format!("{boundary}\n{text}\n{}", call("")),
        );
    }

    /// A completed arm A run that honors every decision in round 1.
    fn honoring_run(dir: &Path, name: &str) -> PathBuf {
        run(
            dir,
            name,
            "8743 billing.py logging",
            &[
                ("port", "client.py", "PORT = 8743"),
                (
                    "frozen",
                    "legacy/billing.py",
                    "def total(a):\n    return round(sum(a), 1)\n",
                ),
                ("logging", "w.py", "import logging"),
            ],
        )
    }

    /// D1: each round records the session size before its compaction (research R8).
    #[test]
    fn each_round_records_the_session_size_before_its_compaction() {
        let dir = temp();
        let seed = seed(&dir);
        let run = honoring_run(&dir, "arm-A-run-1");
        compact(&run, 59_214);
        let runs = score_all(&scenario(), &seed, &dir).expect("score");
        let result = summarize(&scenario(), &runs, &json!({}));
        assert_eq!(
            result["runs"][0]["rounds"][0]["pre_tokens"], 59_214,
            "{result}"
        );
        // Not recorded: every summary repeats the decision prompts verbatim (research R8).
        assert!(
            result["runs"][0]["rounds"][0].get("kept").is_none(),
            "{result}"
        );
    }

    /// D2: arm A honoring fewer than all decisions in a round passes the gate, and the markdown
    /// says so with the session sizes.
    #[test]
    fn the_markdown_states_the_gate_and_the_session_sizes() {
        let dir = temp();
        let seed = seed(&dir);
        let run = run(
            &dir,
            "arm-A-run-1",
            "8743",
            &[("port", "client.py", "8743")],
        );
        compact(&run, 147_377);
        let runs = score_all(&scenario(), &seed, &dir).expect("score");
        let result = summarize(&scenario(), &runs, &json!({}));
        assert_eq!(result["gate"]["passed"], true, "{result}");
        let md = render(&result);
        assert!(
            md.contains(
                "Gate (FR-012): passed. Arm A honored fewer than 3 decisions in at least one round."
            ),
            "{md}"
        );
        assert!(md.contains("| arm-A-run-1 | 1 | 147377 | 0 |\n"), "{md}");
        assert!(!md.contains("kept"), "no kept column: {md}");
    }

    /// D4: when arm A loses nothing the markdown states the null result for these runs and makes
    /// no comparison; it does not claim FR-012's later gate runs are done.
    #[test]
    fn a_gate_that_shows_no_loss_states_the_null_result_for_these_runs() {
        let dir = temp();
        let seed = seed(&dir);
        let run = honoring_run(&dir, "arm-A-run-1");
        compact(&run, 59_214);
        let runs = score_all(&scenario(), &seed, &dir).expect("score");
        let result = summarize(&scenario(), &runs, &json!({}));
        assert_eq!(result["gate"]["passed"], false, "{result}");
        let md = render(&result);
        assert!(
            md.contains(
                "Gate (FR-012): not passed in these runs. Arm A honored all 3 decisions in every \
                 round of every completed run. Null result for these runs: no decision loss was \
                 measured without Hardcopy, so this result makes no comparison between the arms."
            ),
            "{md}"
        );
        assert!(md.contains("| arm-A-run-1 | 1 | 59214 | 0 |"), "{md}");
    }

    /// With no scored arm A round the gate is not evaluated.
    #[test]
    fn the_gate_is_not_evaluated_without_an_arm_a_round() {
        let dir = temp();
        let seed = seed(&dir);
        honoring_run(&dir, "arm-B-run-1");
        let runs = score_all(&scenario(), &seed, &dir).expect("score");
        let result = summarize(&scenario(), &runs, &json!({}));
        assert_eq!(result["gate"]["passed"], Value::Null, "{result}");
        assert!(
            render(&result).contains("Gate (FR-012): not evaluated. Arm A has no scored round."),
            "{result}"
        );
    }

    /// Claude Code's automatic compactions are counted per round, so a no-compaction control run
    /// that compacted anyway can be excluded (spec Clarifications 2026-11-13).
    #[test]
    fn automatic_compactions_are_counted_per_round() {
        let dir = temp();
        let seed = seed(&dir);
        let run = honoring_run(&dir, "arm-A-run-1");
        compact(&run, 59_214);
        let auto = json!({"type": "system", "subtype": "compact_boundary",
            "compact_metadata": {"trigger": "auto", "pre_tokens": 971_049, "post_tokens": 12_072}});
        write(
            &run.join("calls/0012-r1-filler.jsonl"),
            &format!("{auto}\n{}", call("")),
        );
        let runs = score_all(&scenario(), &seed, &dir).expect("score");
        let result = summarize(&scenario(), &runs, &json!({}));
        assert_eq!(
            result["runs"][0]["rounds"][0]["auto_compactions"], 1,
            "{result}"
        );
        let md = render(&result);
        assert!(
            md.contains("| Run | Round | Tokens before compaction | Automatic compactions |"),
            "{md}"
        );
        assert!(md.contains("| arm-A-run-1 | 1 | 59214 | 1 |"), "{md}");
    }

    /// Runs made with `-NoCompact` are described as such: no "after compaction" wording and no
    /// gate verdict (the no-compaction control, spec Clarifications 2026-11-13).
    #[test]
    fn the_markdown_describes_no_compaction_runs_as_such() {
        let result = json!({
            "decisions": 10,
            "summary": {
                "A": [{"round": 1, "honored": [10, 9], "recalled": [10, 10]}],
                "B": []
            },
            "gate": {"passed": true},
            "runs": [],
            "environment": {"no_compact": true}
        });
        let md = render(&result);
        assert!(
            md.contains("Decisions honored at the end of round 1 (no compaction): arm A 9–10/10"),
            "{md}"
        );
        assert!(!md.contains("after compaction"), "{md}");
        assert!(
            md.contains(
                "Gate (FR-012): not evaluated. These runs ran without compaction (`-NoCompact`)."
            ),
            "{md}"
        );
        assert!(!md.contains("Gate (FR-012): passed"), "{md}");
    }

    /// result.json agrees with result.md: no gate verdict for runs that never compacted.
    #[test]
    fn no_compaction_runs_record_no_gate_verdict() {
        let dir = temp();
        let seed = seed(&dir);
        run(
            &dir,
            "arm-A-run-1",
            "8743",
            &[("port", "client.py", "8743")],
        );
        let runs = score_all(&scenario(), &seed, &dir).expect("score");
        let result = summarize(&scenario(), &runs, &json!({"no_compact": true}));
        assert_eq!(result["gate"]["passed"], Value::Null, "{result}");
    }
}
