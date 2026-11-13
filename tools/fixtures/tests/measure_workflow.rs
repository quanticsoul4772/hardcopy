//! The measurement workflow passes the filler count and the budget the owner approves to the
//! driver (006 plan step 4; FR-001, FR-012).

use std::path::Path;

#[test]
fn the_workflow_passes_filler_and_budget_to_the_driver() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/measure.yml");
    let text = std::fs::read_to_string(&path).expect("measure.yml");
    for input in ["filler:", "budget:"] {
        assert!(text.contains(input), "measure.yml has no `{input}` input");
    }
    let call = text
        .lines()
        .find(|l| l.contains("measure-compaction.ps1"))
        .expect("the driver call");
    assert!(call.contains("-Filler ${{ inputs.filler }}"), "{call}");
    assert!(call.contains("-Budget ${{ inputs.budget }}"), "{call}");
}
