"""Project settings."""

from pathlib import Path

from errors import QueueError

QUEUE_NAME = "default"

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def hc_parse_scalar(text):
    """Convert one flat settings value to a Python value."""
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "\"'":
        return text[1:-1]
    lowered = text.lower()
    if lowered in ("true", "false"):
        return lowered == "true"
    if lowered in ("null", "~", ""):
        return None
    try:
        return int(text)
    except ValueError:
        pass
    try:
        return float(text)
    except ValueError:
        return text


def hc_load_settings(path=SETTINGS_PATH):
    """Read flat `key: value` lines from path; return {} if it does not exist.

    Blank lines and full-line comments starting with '#' are skipped.
    Nested lines, lines without ':', and empty keys raise QueueError.
    """
    if not path.exists():
        return {}
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
    except OSError as exc:
        raise QueueError(f"could not read {path}: {exc}") from exc

    settings = {}
    for lineno, raw in enumerate(lines, start=1):
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if raw[0] in " \t":
            raise QueueError(f"{path}:{lineno}: nested settings are not supported")
        if ":" not in stripped:
            raise QueueError(f"{path}:{lineno}: expected 'key: value'")
        key, _, value = stripped.partition(":")
        key = key.strip()
        if not key:
            raise QueueError(f"{path}:{lineno}: empty key")
        settings[key] = hc_parse_scalar(value)
    return settings


EXTRA_SETTINGS = hc_load_settings()
