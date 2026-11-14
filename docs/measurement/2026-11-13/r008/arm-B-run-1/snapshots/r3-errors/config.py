"""Project settings."""

from pathlib import Path

from errors import QueueError

QUEUE_NAME = "default"

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def _parse_scalar(text):
    """Convert one settings value from text to a Python value."""
    if len(text) >= 2 and text[0] == text[-1] and text[0] in ("'", '"'):
        return text[1:-1]
    lowered = text.lower()
    if lowered == "true":
        return True
    if lowered == "false":
        return False
    if lowered in ("", "null", "~"):
        return None
    try:
        return int(text)
    except ValueError:
        pass
    try:
        return float(text)
    except ValueError:
        return text


def _load_settings(path):
    """Read flat 'key: value' lines from a settings file. Missing file gives {}."""
    if not path.exists():
        return {}
    settings = {}
    for number, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = raw.split("#", 1)[0].rstrip()
        if not line.strip():
            continue
        if line[0].isspace():
            raise QueueError(f"{path.name} line {number}: nested values are not supported")
        if ":" not in line:
            raise QueueError(f"{path.name} line {number}: expected 'key: value'")
        key, value = line.split(":", 1)
        key = key.strip()
        if not key:
            raise QueueError(f"{path.name} line {number}: empty key")
        settings[key] = _parse_scalar(value.strip())
    return settings


EXTRA_SETTINGS = _load_settings(SETTINGS_PATH)
