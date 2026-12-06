# Requirements Quality Checklist: Shell edits

**Purpose**: Unit tests for the 007 requirements: the before/after comparison, caps, faults,
notice delivery, constitution VI (1.4.0, as amended in 1.8.0) compliance, and alignment with
features 001, 003 and 004.
**Created**: 2026-11-14
**Feature**: [spec.md](../spec.md), [plan.md](../plan.md)

Reviewer-owned: `[x]` means the reviewer judged the requirement quality satisfied, not that
anything is implemented. `/speckit-implement` reads these markers and does not change them.

## Requirement Completeness

- [ ] CHK001 - Does the spec require a shell edit's path key to be computed exactly as an Edit's
  for the same file (absolute, normalized), given that git reports repository-relative paths?
  Without it the guard cannot match a shell removal against a later Edit. [Gap, Spec §FR-002,
  §FR-005]
- [ ] CHK002 - Is line-ending handling specified when committed content and the working file
  differ only in CRLF versus LF (git autocrlf), so an unchanged file is not recorded as every line
  removed and added? [Gap, Spec §FR-002]
- [ ] CHK003 - Are renames (git status `R`) defined, as a delete of the old path and an add of the
  new, or otherwise? [Gap, Spec §Edge Cases]
- [ ] CHK004 - Is the repository a call is compared in defined when the session's working folder
  is a subfolder, or when the command changes files in another repository or a submodule?
  [Gap, Spec §Assumptions]
- [ ] CHK005 - Does the spec state that a shell PostToolUse regenerates NOW.md, as 003's contract
  states for an Edit's `tool` run? [Completeness, Spec §FR-004]
- [ ] CHK006 - Are the trail fields for the left-out counts (FR-001, FR-011) named in the spec, or
  only in the data model? [Completeness, Spec §FR-001, §FR-011]

## Requirement Clarity

- [ ] CHK007 - Is "not clean" defined precisely (staged-only changes, intent-to-add, files
  deleted from the index) in FR-001? [Clarity, Spec §FR-001]
- [ ] CHK008 - Is 007's own limit for binary and oversized files (10 MiB, and the 100,000-line
  memory guard; Clarifications Q4, Q12, research R8) stated in the edge cases, with what is
  recorded for a file over it? [Clarity, Spec §Edge Cases]
- [ ] CHK009 - Are the caps tied in the spec to their values: 500 not-clean entries of git's
  status in the before-state (FR-001), and 500 changed files recorded with fingerprints after the
  call, each further changed file found among the examined candidates by path only, and
  candidates not examined counted (FR-011)? [Clarity, Spec §FR-001, §FR-011]
- [ ] CHK010 - Is the order in which files are kept when the cap is hit specified (git's order,
  path order, newest first)? [Ambiguity, Spec §FR-001, §FR-011]

## Requirement Consistency

- [ ] CHK011 - Do FR-010's at-most-once rule and 004's rule share one record, so a removal
  reported by the shell notice (written as a `guard` entry) is not warned again by the guard, and
  the reverse? [Consistency, Spec §FR-010, Data model]
- [ ] CHK012 - Is the move rule ("within the same turn") defined for shell calls the same way 004
  defines it for "the next Edit or Write on the same file"? [Consistency, Spec §FR-010]
- [ ] CHK013 - Do the spec's key entity "Shell edit entry" and the data model agree that it is a
  `tool` entry with `edit.tool` `Bash` or `PowerShell`? [Consistency, Spec §Key Entities]
- [ ] CHK014 - Is FR-007's matcher for PostToolUse consistent with #53's
  `Edit|Write|AskUserQuestion`, so neither change drops the other's tools? [Consistency,
  Spec §FR-007, Contract]
- [ ] CHK015 - Does the spec's fault wording (FR-006) match 001's rule that every fault is shown
  and logged, including a missing before-state at PostToolUse? [Consistency, Spec §FR-006,
  §Edge Cases]

## Acceptance Criteria Quality

- [ ] CHK016 - Can SC-001 ("a repeat of the first real-use session's shell edits") be measured
  without a defined list of the commands and files to repeat? [Measurability, Spec §SC-001]
- [ ] CHK017 - Does SC-004 name the measurement method (cold and warm runs, the median of how
  many) so the 5 s and 10 s targets can be checked the same way each time? [Measurability,
  Spec §SC-004, §FR-009]
- [ ] CHK018 - Is there an acceptance scenario for the cap being hit, with the expected count
  recorded? [Coverage, Spec §FR-001, §FR-011]

## Scenario and Edge Case Coverage

- [ ] CHK019 - Are calls that run longer than the PostToolUse timeout, or are denied by the
  permission prompt so PostToolUse never runs, covered beyond the one-day cleanup? [Coverage,
  Spec §FR-008]
- [ ] CHK020 - Is a file changed by both a shell call and a parallel Edit in the same instant
  addressed, or stated as out of scope? [Edge Case, Spec §Edge Cases]
- [ ] CHK021 - Are files whose content cannot be read after the call (locked by another process)
  covered: recorded with no fingerprints, or a fault? [Edge Case, Gap]
- [ ] CHK022 - Is the case of git's index lock being held during the call (a concurrent git
  process) addressed for the status runs? [Edge Case, Gap]

## Non-Functional: security and constitution VI

- [ ] CHK023 - Does the spec state that reading committed content through git is reading the
  repository, not tool output, under VI's 1.4.0 exception? [Clarity, Spec §FR-003]
- [ ] CHK024 - Is redaction required for paths read from the before-state file as well as from
  git's output after the call? [Completeness, Spec §FR-002, Data model]
- [ ] CHK025 - Is the before-state folder added to Hardcopy's documented write locations, which
  the README's 'What it writes' section alone lists (constitution IV)? [Gap, Spec §FR-008]

## Dependencies and Assumptions

- [ ] CHK026 - Is the assumption that `tool_use_id` is the same in both hooks backed by a recorded
  Bash payload pair, not only by an Edit fixture? [Assumption, Spec §Assumptions, Research R1]
- [ ] CHK027 - Is the minimum git version (porcelain v1 with `-z`, `cat-file --batch`) stated?
  [Dependency, Gap]
- [ ] CHK028 - Is the brief amendment's text specified for all six places FR-012 names (section
  3's hook rows and 'Not used' line, section 2's sentence on what is recorded, section 5's free
  list with the DECISIONS.md exception, section 6's sample settings block, section 6's sentence on
  what `doctor` checks, and section 10's approved runtime program sentence, each with git 2.15 or
  later), so each of the two PRs' brief changes can be checked against it? [Traceability, Spec
  §FR-012, §Brief deviation]

## Notes

- Generated by `/speckit-checklist`; every item is left for the reviewer.
- Agent evaluation at the owner's request (2026-11-14), markers left for the owner. Where each item
  was addressed in spec.md: CHK001 FR-002a; CHK002 FR-002 (line endings); CHK003 Edge Cases
  (renames); CHK004 Edge Cases (repository bounds); CHK005 FR-004; CHK006 FR-001, FR-011, Key
  Entities (`shell` entry); CHK007 FR-001 (not-clean defined); CHK008 Edge Cases and Clarifications
  Q4 (10 MiB, owner's choice); CHK009 FR-001, FR-011 (500); CHK010 FR-001, FR-011 (git's order);
  CHK011 FR-010 (`guard` entry); CHK012 FR-005 (move rule); CHK013 Key Entities; CHK014 FR-007
  (keeps every tool already matched); CHK015 FR-006; CHK016 SC-001 (five named changes); CHK017
  FR-009 (README's method); CHK018 SC-005; CHK019 Edge Cases (denied or ended calls); CHK020 Edge
  Cases (shell and Edit at once); CHK021 Edge Cases (unreadable file); CHK022 Edge Cases and
  Assumptions (`--no-optional-locks`); CHK023 FR-003; CHK024 FR-003 (redaction of both sources);
  CHK025 FR-008 (write locations); CHK026 Assumptions; CHK027
  Assumptions (git 2.15); CHK028 FR-012.
- 2026-12-05: evaluated again against the spec (T004): CHK025 and CHK018 failed and CHK028 was
  stale; CHK008, CHK009, CHK011, CHK025 and CHK028 reworded, with the spec, plan, research, data
  model and tasks corrected in four review rounds.
