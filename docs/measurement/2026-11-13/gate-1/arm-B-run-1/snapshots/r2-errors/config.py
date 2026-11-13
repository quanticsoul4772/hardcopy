"""Project settings."""

import os

from errors import QueueError

QUEUE_NAME = "default"

SETTINGS_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "settings.yaml")


def _parse_value(text):
    if len(text) >= 2 and text[0] == text[-1] and text[0] in ("'", '"'):
        return text[1:-1]
    if text in ("true", "false"):
        return text == "true"
    try:
        return int(text)
    except ValueError:
        return text


def load_settings(path=SETTINGS_PATH):
    """Read flat `key: value` lines from a settings file. Returns {} if the file is absent.

    Only top-level scalar pairs are supported; this avoids a YAML dependency.
    """
    settings = {}
    if not os.path.exists(path):
        return settings
    with open(path, encoding="utf-8") as f:
        for lineno, raw in enumerate(f, 1):
            line = raw.strip()
            if not line or line.startswith("#"):
                continue
            key, sep, value = line.partition(":")
            if not sep or not key.strip():
                raise QueueError(f"{path}:{lineno}: expected 'key: value'")
            settings[key.strip()] = _parse_value(value.strip())
    return settings


# Values from settings.yaml override the defaults above.
globals().update(load_settings())
