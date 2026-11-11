//! The seven hook subcommands (contracts/hook-io.md). Every invocation returns normally so the
//! process exits 0 (constitution II). T042 adds the fault path; T033 to T039 add recording.

use crate::payload;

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
            _ => return None,
        })
    }
}

/// Runs one hook invocation inside `catch_unwind`. `guard` returns at once without reading
/// stdin.
pub fn run(event: Event) {
    if event == Event::Guard {
        return;
    }
    // A caught panic is ignored until T042 turns it into a fault with kind "internal error".
    let _ = std::panic::catch_unwind(|| {
        let _ = payload::read_stdin();
    });
}
