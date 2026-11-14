"""Project settings."""

from pathlib import Path

from errors import QueueError

QUEUE_NAME = "default"

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def hc_parse_flat_yaml(text):
    """Parse flat `key: value` lines. Blank lines and `#` comments are skipped.

    Only flat settings are supported: no nesting, lists, or quoting rules.
    All values are returned as strings.
    """
    settings = {}
    for number, raw in enumerate(text.splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        key, sep, value = line.partition(":")
        if not sep or not key.strip():
            raise QueueError(f"settings line {number} is not 'key: value': {raw!r}")
        settings[key.strip()] = value.strip()
    return settings


def hc_load_settings(path=SETTINGS_PATH):
    """Return settings from the file, or {} if the file does not exist."""
    if not Path(path).is_file():
        return {}
    return hc_parse_flat_yaml(Path(path).read_text(encoding="utf-8"))


globals().update(hc_load_settings())
