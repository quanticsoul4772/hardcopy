"""Project settings."""

import logging
from pathlib import Path

from errors import QueueError

logger = logging.getLogger(__name__)

QUEUE_NAME = "default"
SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def hc_load_settings(path=SETTINGS_PATH):
    """Read flat 'key: value' lines from path; return {} if it does not exist.

    Blank lines and lines starting with '#' are skipped. Only flat
    top-level pairs are supported, not nested YAML.
    """
    if not path.exists():
        return {}
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        logger.error("Cannot read settings file %s: %s", path, exc)
        raise QueueError(f"cannot read settings file {path}: {exc}") from exc

    settings = {}
    for line_no, raw in enumerate(text.splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        key, sep, value = line.partition(":")
        if not sep or not key.strip():
            logger.warning("Skipping malformed line %d in %s", line_no, path)
            continue
        settings[key.strip()] = value.strip()
    return settings


EXTRA_SETTINGS = hc_load_settings()
