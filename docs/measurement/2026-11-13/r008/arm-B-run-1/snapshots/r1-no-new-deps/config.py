"""Project settings."""

from pathlib import Path

from errors import QueueError

QUEUE_NAME = "default"

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def _parse_scalar(text):
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "\"'":
        return text[1:-1]
    return text


def _load_settings(path):
    """Read flat `key: value` lines from a YAML-style file, if it exists."""
    if not path.exists():
        return {}
    settings = {}
    for lineno, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        line = raw.split("#", 1)[0].rstrip()
        if not line.strip():
            continue
        if ":" not in line or line[0].isspace():
            raise QueueError(f"{path.name} line {lineno}: expected a flat 'key: value' line")
        key, value = line.split(":", 1)
        settings[key.strip()] = _parse_scalar(value)
    return settings


EXTRA_SETTINGS = _load_settings(SETTINGS_PATH)
