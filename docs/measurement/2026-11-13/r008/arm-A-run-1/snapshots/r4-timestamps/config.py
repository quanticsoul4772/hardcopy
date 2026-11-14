"""Project settings."""

import logging
from pathlib import Path

from errors import QueueError

logger = logging.getLogger(__name__)

QUEUE_NAME = "default"

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def hc_load_settings(path=SETTINGS_PATH):
    """Read flat `key: value` lines from the settings file, if it exists.

    Blank lines and lines starting with '#' are skipped. Malformed lines are
    logged and skipped. Returns a dict of the settings found.
    """
    settings = {}
    if not Path(path).exists():
        return settings
    try:
        lines = Path(path).read_text(encoding="utf-8").splitlines()
    except OSError as exc:
        logger.error("Could not read settings file %s: %s", path, exc)
        raise QueueError(f"Could not read settings file {path}") from exc
    for number, line in enumerate(lines, start=1):
        stripped = line.strip()
        if not stripped or stripped.startswith("#"):
            continue
        key, sep, value = stripped.partition(":")
        if not sep or not key.strip():
            logger.warning("Skipping malformed line %d in %s", number, path)
            continue
        settings[key.strip()] = value.strip()
    return settings


EXTRA_SETTINGS = hc_load_settings()
