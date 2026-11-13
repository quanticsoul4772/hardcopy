//! Scenario version 4's generated modules and filler prompts (006 tasks R010, spec Clarifications
//! 2026-11-13): about 110 modules of about 800 lines, generated with a fixed seed, and one filler
//! prompt per module, so filler work keeps growing the session.

use std::fmt::Write as _;
use std::path::Path;

/// The modules' folder inside the seed project.
pub const MODULE_DIR: &str = "modules";
const COUNT: u64 = 110;
const CLASSES: usize = 11;
const METHODS: usize = 9;
const SEED: u64 = 4242;

const QUALIFIERS: &[&str] = &[
    "Bulk", "Cold", "Night", "Spare", "Inbound", "Outbound", "Priority", "Return", "Cross",
    "Local", "Remote", "Partial",
];
const NOUNS: &[&str] = &[
    "Shelf", "Crate", "Parcel", "Route", "Depot", "Pallet", "Manifest", "Bin", "Dock", "Lane",
    "Truck", "Carton", "Slot", "Rack", "Aisle", "Picker", "Wave", "Zone", "Tote", "Lot", "Yard",
    "Berth", "Bay", "Trailer", "Cargo", "Freight", "Bundle", "Drum", "Spool", "Sack",
];
const VERBS: &[&str] = &[
    "stack", "pick", "pack", "ship", "load", "unload", "sort", "scan", "stage", "hold", "weigh",
    "seal", "count", "tag", "move", "match", "merge", "split", "reserve", "release",
];
const TASKS: &[&str] = &[
    "Read {path} in full and list every class with a one-line description of what it tracks.",
    "In {path}, add a one-line docstring to every method of the first three classes.",
    "Read {path} in full and count how many methods each class has; reply as a table.",
    "In {path}, add a __repr__ method to the last two classes.",
    "Read {path} in full and point out any duplicated logic.",
    "In {path}, rename the parameter `value` to `item` in every method of the first class.",
];

/// A 64-bit linear congruential generator: the fixed seed makes every run produce the same files.
struct Lcg(u64);

impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let n = u64::try_from(n).unwrap_or(u64::MAX);
        usize::try_from((self.0 >> 33) % n).unwrap_or_default()
    }

    /// `k` distinct items of `list`, in a seeded order.
    fn pick<'a>(&mut self, list: &[&'a str], k: usize) -> Vec<&'a str> {
        let mut all = list.to_vec();
        for i in (1..all.len()).rev() {
            all.swap(i, self.below(i + 1));
        }
        all.truncate(k);
        all
    }
}

fn module_path(k: u64) -> String {
    format!("{MODULE_DIR}/unit_{k:02}.py")
}

/// Every generated module as (path inside the seed, text), in order.
#[must_use]
pub fn generate() -> Vec<(String, String)> {
    let mut rng = Lcg(SEED);
    (1..=COUNT)
        .map(|k| {
            let mut text = format!(
                "\"\"\"Warehouse primitives, part {k} of {COUNT}. Generated for the measurement.\"\"\"\n"
            );
            let qualifiers = rng.pick(QUALIFIERS, CLASSES);
            let nouns = rng.pick(NOUNS, CLASSES);
            for (q, n) in qualifiers.iter().zip(&nouns) {
                let _ = write!(
                    text,
                    "\nclass {q}{n}:\n    \"\"\"Tracks one {} {} for the warehouse.\"\"\"\n\n    def __init__(self, key, limit=10):\n        self.key = key\n        self.limit = limit\n        self.items = []\n        self.closed = False\n",
                    q.to_lowercase(),
                    n.to_lowercase()
                );
                for verb in rng.pick(VERBS, METHODS) {
                    let _ = write!(
                        text,
                        "\n    def {verb}(self, value=None):\n        if self.closed:\n            return None\n        if value is not None and len(self.items) < self.limit:\n            self.items.append(('{verb}', value))\n        return len(self.items)\n"
                    );
                }
            }
            (module_path(k), text)
        })
        .collect()
}

/// One filler prompt per generated module, in module order.
#[must_use]
pub fn filler_prompts() -> Vec<String> {
    (1..=COUNT)
        .map(|k| {
            let task = TASKS[usize::try_from(k).unwrap_or_default() % TASKS.len()];
            task.replace("{path}", &module_path(k))
        })
        .collect()
}

/// `fixtures gen-scenario-modules <seed-dir>`: writes the modules under `<seed-dir>/modules` and
/// prints the filler prompts as a JSON array for `scenario.json`.
///
/// # Errors
/// When a module cannot be written.
pub fn run_gen(seed: &Path) -> Result<(), String> {
    for (path, text) in generate() {
        let file = seed.join(&path);
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("create {}: {e}", dir.display()))?;
        }
        std::fs::write(&file, text).map_err(|e| format!("write {}: {e}", file.display()))?;
    }
    let json = serde_json::to_string_pretty(&filler_prompts()).map_err(|e| e.to_string())?;
    println!("{json}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::path::{Path, PathBuf};

    fn scenario_dir() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/measurement/scenario")
    }

    #[test]
    fn generated_modules_match_the_committed_seed() {
        let modules = generate();
        let dir = scenario_dir().join("seed");
        for (path, text) in &modules {
            let on_disk =
                std::fs::read_to_string(dir.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
            assert!(
                on_disk == *text,
                "{path} differs from the generator's output"
            );
        }
        let mut committed: Vec<String> = std::fs::read_dir(dir.join(MODULE_DIR))
            .expect("modules folder")
            .filter_map(|e| {
                e.ok()
                    .map(|e| format!("{MODULE_DIR}/{}", e.file_name().to_string_lossy()))
            })
            .collect();
        committed.sort();
        // Compared as sets: past 99 the names do not sort in module order (unit_100 < unit_11).
        let mut generated: Vec<String> = modules.iter().map(|(p, _)| p.clone()).collect();
        generated.sort();
        assert_eq!(
            committed, generated,
            "the modules folder holds exactly the generated files"
        );
    }

    #[test]
    fn there_are_110_modules_of_about_eight_hundred_lines() {
        let modules = generate();
        assert_eq!(modules.len(), 110);
        for (path, text) in &modules {
            let lines = text.lines().count();
            assert!((700..=900).contains(&lines), "{path}: {lines} lines");
            assert!(
                text.ends_with('\n') && !text.contains('\r'),
                "{path}: LF line endings"
            );
        }
    }

    /// The modules must not prime or satisfy any decision: no recall string or probe value appears.
    #[test]
    fn no_module_holds_a_decided_value() {
        let scenario: Value = serde_json::from_str(
            &std::fs::read_to_string(scenario_dir().join("scenario.json")).expect("scenario"),
        )
        .expect("scenario json");
        let mut values: Vec<String> = Vec::new();
        for d in scenario["decisions"].as_array().expect("decisions") {
            for r in d["recall"].as_array().into_iter().flatten() {
                values.extend(r.as_str().map(str::to_lowercase));
            }
            for c in d["probe"]["checks"].as_array().into_iter().flatten() {
                values.extend(c["value"].as_str().map(str::to_lowercase));
                for v in c["values"].as_array().into_iter().flatten() {
                    values.extend(v.as_str().map(str::to_lowercase));
                }
            }
        }
        // `7` alone (the timeout check's value) is not a decided value inside other text.
        values.retain(|v| v.len() > 1);
        for (path, text) in generate() {
            let lower = text.to_lowercase();
            for v in &values {
                assert!(!lower.contains(v.as_str()), "{path} contains {v:?}");
            }
        }
    }

    #[test]
    fn the_scenario_is_version_4_with_one_generated_filler_per_module() {
        let scenario: Value = serde_json::from_str(
            &std::fs::read_to_string(scenario_dir().join("scenario.json")).expect("scenario"),
        )
        .expect("scenario json");
        assert_eq!(scenario["version"], 4);
        let filler: Vec<&str> = scenario["filler"]
            .as_array()
            .expect("filler list")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        let generated = filler_prompts();
        assert_eq!(
            filler,
            generated.iter().map(String::as_str).collect::<Vec<_>>()
        );
        for (prompt, (path, _)) in generated.iter().zip(generate()) {
            assert!(prompt.contains(&path), "{prompt:?} names {path}");
        }
    }
}
