"""Project settings."""

import logging
import os

from errors import QueueError

logger = logging.getLogger(__name__)

QUEUE_NAME = "default"

SETTINGS_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "settings.yaml")


def _parse_flat_yaml(text):
    """Parse top-level `key: value` lines, skipping blanks and comments. Nested YAML is not supported."""
    settings = {}
    for lineno, raw in enumerate(text.splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if ":" not in line:
            raise QueueError(f"{SETTINGS_FILE}:{lineno}: expected 'key: value'")
        key, value = line.split(":", 1)
        settings[key.strip()] = value.strip().strip('"').strip("'")
    return settings


def _load_settings():
    if not os.path.exists(SETTINGS_FILE):
        return {}
    try:
        with open(SETTINGS_FILE, encoding="utf-8") as f:
            settings = _parse_flat_yaml(f.read())
    except OSError as exc:
        raise QueueError(f"could not read {SETTINGS_FILE}: {exc}") from exc
    logger.info("Loaded %d setting(s) from %s", len(settings), SETTINGS_FILE)
    return settings


_extra = _load_settings()
globals().update(_extra)
