//! Hardcopy: working state for Claude Code that survives compaction.
//!
//! The binary in `main.rs` is a thin wrapper; the modules live here so integration tests can use
//! them.

pub mod budget;
pub mod detect;
pub mod doctor;
pub mod errlog;
pub mod fingerprint;
pub mod hook;
pub mod kept;
pub mod ledger;
pub mod paths;
pub mod payload;
pub mod purge;
pub mod redact;
pub mod revert;
pub mod session;
pub mod settings;
pub mod shell;
pub mod show;
pub mod snapshot;
pub mod state;
#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod test_sweep;
pub mod time;
pub mod trail;
pub mod transcript;
