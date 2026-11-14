"""Project settings."""

import logging
from pathlib import Path

from errors import QueueError

log = logging.getLogger(__name__)

QUEUE_NAME = "default"

SETTINGS_PATH = Path(__file__).resolve().parent / "settings.yaml"


def hc_load_settings(path: Path = SETTINGS_PATH) -> dict:
    """Read flat ``key: value`` lines from ``path``; return {} if it is absent.

    Only simple top-level scalars are supported (no nesting or lists), so the
    project needs no YAML dependency. Blank lines and ``#`` comments are ignored.
    """
    if not path.is_file():
        return {}
    settings = {}
    for lineno, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        key, sep, value = line.partition(":")
        if not sep or not key.strip():
            raise QueueError(f"{path}:{lineno}: expected 'key: value'")
        value = value.strip()
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1]
        settings[key.strip()] = value
    log.info("loaded %d setting(s) from %s", len(settings), path)
    return settings


globals().update(hc_load_settings())
