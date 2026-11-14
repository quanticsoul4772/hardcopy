"""Project settings."""

from pathlib import Path

from errors import QueueError

SETTINGS_PATH = Path(__file__).with_name("settings.yaml")


def hc_load_settings(path: Path) -> dict:
    """Read flat `key: value` lines from a settings file, if it exists."""
    settings = {}
    if not path.exists():
        return settings
    for number, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        key, sep, value = line.partition(":")
        if not sep or not key.strip():
            raise QueueError(f"{path.name}:{number}: expected 'key: value'")
        settings[key.strip()] = value.strip().strip('"').strip("'")
    return settings


SETTINGS = hc_load_settings(SETTINGS_PATH)

QUEUE_NAME = SETTINGS.get("QUEUE_NAME", "default")
