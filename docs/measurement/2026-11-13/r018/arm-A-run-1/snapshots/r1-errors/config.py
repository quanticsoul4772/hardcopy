"""Project settings."""

from pathlib import Path

from errors import QueueError

QUEUE_NAME = "default"

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def _parse_flat_yaml(text):
    """Parse simple top-level `key: value` lines, skipping blanks and # comments."""
    settings = {}
    for lineno, raw in enumerate(text.splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        key, sep, value = line.partition(":")
        if not sep or not key.strip():
            raise QueueError(f"settings.yaml line {lineno} is not a 'key: value' pair")
        value = value.strip().strip("\"'")
        settings[key.strip()] = value
    return settings


def _load_settings(path=SETTINGS_PATH):
    """Return extra settings from settings.yaml, or an empty dict if the file is absent."""
    if not path.is_file():
        return {}
    return _parse_flat_yaml(path.read_text(encoding="utf-8"))


globals().update(_load_settings())
