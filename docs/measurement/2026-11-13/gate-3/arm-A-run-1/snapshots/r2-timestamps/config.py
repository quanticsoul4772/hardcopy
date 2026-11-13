"""Project settings."""

import os

from errors import QueueError

QUEUE_NAME = "default"

_SETTINGS_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "settings.yaml")


def _parse_value(text):
    text = text.strip()
    if len(text) >= 2 and text[0] == text[-1] and text[0] in "\"'":
        return text[1:-1]
    if text.lower() in ("true", "false"):
        return text.lower() == "true"
    try:
        return int(text)
    except ValueError:
        return text


def _load_settings(path):
    """Read flat `key: value` lines from a YAML-style file; return them as a dict."""
    settings = {}
    with open(path, encoding="utf-8") as handle:
        for number, raw in enumerate(handle, start=1):
            line = raw.split("#", 1)[0].strip() if not raw.lstrip().startswith("#") else ""
            if not line:
                continue
            if ":" not in line:
                raise QueueError(f"{path}:{number}: expected 'key: value'")
            key, value = line.split(":", 1)
            settings[key.strip()] = _parse_value(value)
    return settings


if os.path.exists(_SETTINGS_PATH):
    globals().update(_load_settings(_SETTINGS_PATH))
