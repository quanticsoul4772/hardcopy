//! Scenario version 4's generated modules and filler prompts (006 tasks R010, spec Clarifications
//! 2026-11-13): about 90 modules of about 800 lines, generated with a fixed seed, and one filler
//! prompt per module, so filler work keeps growing the session.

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
        let generated: Vec<String> = modules.iter().map(|(p, _)| p.clone()).collect();
        assert_eq!(
            committed, generated,
            "the modules folder holds exactly the generated files"
        );
    }

    #[test]
    fn there_are_ninety_modules_of_about_eight_hundred_lines() {
        let modules = generate();
        assert_eq!(modules.len(), 90);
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
