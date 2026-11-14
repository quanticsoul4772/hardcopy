"""Project settings."""

import logging
from pathlib import Path

logger = logging.getLogger(__name__)

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"

QUEUE_NAME = "default"


def hc_load_settings(path=SETTINGS_PATH):
    """Read flat `key: value` pairs from a settings file if it exists.

    Uses only the standard library, so no YAML package is required. Blank
    lines and lines starting with `#` are skipped. Values are kept as strings
    with surrounding quotes removed.
    """
    if not Path(path).is_file():
        return {}
    settings = {}
    for lineno, raw in enumerate(Path(path).read_text(encoding="utf-8").splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        key, sep, value = line.partition(":")
        if not sep or not key.strip():
            logger.warning("Ignoring malformed line %d in %s", lineno, path)
            continue
        value = value.strip().strip('"').strip("'")
        settings[key.strip()] = value
    logger.info("Loaded %d setting(s) from %s", len(settings), path)
    return settings


EXTRA_SETTINGS = hc_load_settings()

# Extra settings are added as module attributes, but never override the
# built-in values defined above.
for _key, _value in EXTRA_SETTINGS.items():
    if _key not in globals():
        globals()[_key] = _value
