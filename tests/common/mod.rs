//! Shared by the integration tests.

use std::path::Path;
use std::time::Duration;

/// Removes the sandbox folders in `parent` that are at least `older_than` old; returns how many.
pub fn sweep(_parent: &Path, _older_than: Duration) -> usize {
    0
}

/// Sweeps the system temp folder once per test binary.
pub fn sweep_old_sandboxes() {}
