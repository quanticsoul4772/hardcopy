"""Project settings."""

import logging
from pathlib import Path

logger = logging.getLogger(__name__)

QUEUE_NAME = "default"

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def hc_load_settings(path=SETTINGS_PATH):
    """Read flat `key: value` lines from a settings file; return {} if it is absent."""
    if not path.exists():
        return {}
    settings = {}
    for line_number, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        key, sep, value = line.partition(":")
        if not sep or not key.strip():
            logger.warning("Ignoring malformed line %d in %s", line_number, path)
            continue
        settings[key.strip()] = value.strip()
    return settings


EXTRA_SETTINGS = hc_load_settings()

for _key, _value in EXTRA_SETTINGS.items():
    if _key not in globals():
        globals()[_key] = _value
