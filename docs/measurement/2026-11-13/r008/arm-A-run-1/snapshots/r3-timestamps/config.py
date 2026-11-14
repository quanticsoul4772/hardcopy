"""Project settings."""

import logging
from pathlib import Path

logger = logging.getLogger(__name__)

QUEUE_NAME = "default"
SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def hc_load_settings(path=SETTINGS_PATH):
    """Read flat `key: value` lines from the settings file; return {} if it is missing."""
    settings = {}
    if not Path(path).exists():
        return settings
    for number, line in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), start=1):
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        key, sep, value = stripped.partition(":")
        if not sep or not key.strip():
            logger.warning("ignoring malformed line %d in %s", number, path)
            continue
        settings[key.strip()] = value.strip()
    return settings


EXTRA_SETTINGS = hc_load_settings()
for _key, _value in EXTRA_SETTINGS.items():
    if _key not in globals():
        globals()[_key] = _value
