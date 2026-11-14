"""Project settings."""

import logging
import os

from errors import QueueError

log = logging.getLogger(__name__)

QUEUE_NAME = "default"

HC_SETTINGS_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "settings.yaml")


def hc_parse_flat_yaml(text: str, source: str = "settings.yaml") -> dict:
    """Parse top-level `key: value` lines. Nested or list syntax is rejected."""
    settings = {}
    for lineno, raw in enumerate(text.splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if raw[0] in " \t" or line.startswith("- "):
            raise QueueError(f"{source}:{lineno}: nested or list values are not supported")
        if ":" not in line:
            raise QueueError(f"{source}:{lineno}: expected 'key: value'")
        key, _, value = line.partition(":")
        key = key.strip()
        value = value.split(" #", 1)[0].strip()
        if not key:
            raise QueueError(f"{source}:{lineno}: missing key")
        settings[key] = _hc_scalar(value)
    return settings


def _hc_scalar(value: str):
    if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
        return value[1:-1]
    lowered = value.lower()
    if lowered in ("true", "false"):
        return lowered == "true"
    try:
        return int(value)
    except ValueError:
        pass
    try:
        return float(value)
    except ValueError:
        return value


def hc_load_settings(path: str = HC_SETTINGS_PATH) -> dict:
    """Return settings from the YAML file, or {} if the file does not exist."""
    if not os.path.exists(path):
        log.debug("no settings file at %s", path)
        return {}
    with open(path, encoding="utf-8") as fh:
        settings = hc_parse_flat_yaml(fh.read(), source=path)
    log.info("loaded %d setting(s) from %s", len(settings), path)
    return settings


globals().update(hc_load_settings())
