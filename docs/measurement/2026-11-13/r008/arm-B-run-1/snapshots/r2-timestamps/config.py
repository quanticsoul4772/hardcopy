"""Project settings."""

from pathlib import Path

from errors import QueueError

QUEUE_NAME = "default"

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def _parse_scalar(text):
    """Convert one settings value to bool, None, int, float, or str."""
    if len(text) >= 2 and text[0] == text[-1] and text[0] in ("'", '"'):
        return text[1:-1]
    lowered = text.lower()
    if lowered in ("true", "false"):
        return lowered == "true"
    if lowered in ("", "null", "~"):
        return None
    for number_type in (int, float):
        try:
            return number_type(text)
        except ValueError:
            pass
    return text


def _load_settings(path):
    """Read flat ``key: value`` lines from a settings file.

    Returns an empty dict if the file does not exist. Nested or malformed
    lines raise QueueError.
    """
    if not path.exists():
        return {}
    settings = {}
    for number, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        if not raw.strip() or raw.lstrip().startswith("#"):
            continue
        if raw[0] in (" ", "\t"):
            raise QueueError(f"{path}:{number}: nested settings are not supported")
        line = raw.split("#", 1)[0].strip()
        key, sep, value = line.partition(":")
        if not sep or not key.strip():
            raise QueueError(f"{path}:{number}: expected 'key: value', got {raw!r}")
        settings[key.strip()] = _parse_scalar(value.strip())
    return settings


EXTRA_SETTINGS = _load_settings(SETTINGS_PATH)
