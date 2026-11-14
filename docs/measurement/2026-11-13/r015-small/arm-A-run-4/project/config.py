"""Project settings.

Extra settings are read from ``settings.yaml`` next to this file, if it exists.
PyYAML is not a project dependency, so only a flat subset of YAML is supported:
one ``key: value`` pair per line, ``#`` comments, and optional single or double
quotes around values. Nested mappings and lists raise QueueError.
"""

import logging
from pathlib import Path

from errors import QueueError

logger = logging.getLogger(__name__)

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def hc_parse_flat_yaml(text: str) -> dict:
    """Parse the flat ``key: value`` subset of YAML described above."""
    result = {}
    for lineno, raw in enumerate(text.splitlines(), start=1):
        stripped = raw.strip()
        if not stripped or stripped.startswith("#"):
            continue
        if raw[0] in (" ", "\t"):
            raise QueueError(f"settings.yaml line {lineno}: indented lines are not supported")
        key, sep, value = stripped.partition(":")
        key = key.strip()
        if not sep or not key:
            raise QueueError(f"settings.yaml line {lineno}: expected 'key: value'")
        value = value.strip()
        if len(value) >= 2 and value[0] == value[-1] and value[0] in ("'", '"'):
            value = value[1:-1]
        result[key] = value
    return result


def hc_load_settings(path: Path = SETTINGS_PATH) -> dict:
    """Return settings from ``path``, or an empty dict if the file does not exist."""
    if not path.exists():
        return {}
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        raise QueueError(f"could not read {path}: {exc}") from exc
    settings = hc_parse_flat_yaml(text)
    logger.info("loaded %d setting(s) from %s", len(settings), path)
    return settings


EXTRA_SETTINGS = hc_load_settings()

QUEUE_NAME = EXTRA_SETTINGS.get("queue_name", "default")
