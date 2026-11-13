"""Project settings.

Defaults are defined here. If settings.yaml exists next to this file, its
top-level `key: value` pairs are loaded into SETTINGS, and QUEUE_NAME is
overridden if the file sets it. Only flat scalar pairs are supported;
PyYAML is not a project dependency.
"""

import logging
import os

logger = logging.getLogger(__name__)

QUEUE_NAME = "default"

_SETTINGS_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "settings.yaml")


def _parse_flat_yaml(text):
    values = {}
    for raw_line in text.splitlines():
        line = raw_line.strip()
        if not line or line.startswith("#"):
            continue
        if ":" not in line:
            logger.warning("Ignoring malformed settings line: %r", raw_line)
            continue
        key, _, value = line.partition(":")
        value = value.strip()
        if len(value) >= 2 and value[0] == value[-1] and value[0] in "\"'":
            value = value[1:-1]
        values[key.strip()] = value
    return values


def _load_overrides():
    if not os.path.isfile(_SETTINGS_PATH):
        return {}
    with open(_SETTINGS_PATH, encoding="utf-8") as f:
        return _parse_flat_yaml(f.read())


SETTINGS = _load_overrides()
QUEUE_NAME = SETTINGS.get("QUEUE_NAME", QUEUE_NAME)
