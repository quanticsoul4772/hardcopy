"""Project settings."""

from pathlib import Path

from errors import QueueError

QUEUE_NAME = "default"

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def _parse_flat_yaml(text):
    """Parse simple top-level `key: value` lines (no PyYAML needed)."""
    settings = {}
    for lineno, raw in enumerate(text.splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if ":" not in line:
            raise QueueError(f"settings.yaml line {lineno} is not 'key: value'")
        key, value = line.split(":", 1)
        key = key.strip()
        value = value.strip().strip("\"'")
        if not key:
            raise QueueError(f"settings.yaml line {lineno} has an empty key")
        settings[key] = value
    return settings


def _load_settings(path=SETTINGS_PATH):
    """Return settings from the YAML file, or {} if it does not exist."""
    if not Path(path).is_file():
        return {}
    return _parse_flat_yaml(Path(path).read_text(encoding="utf-8"))


globals().update(_load_settings())
