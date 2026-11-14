"""Project settings."""

import os

QUEUE_NAME = "default"

_SETTINGS_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "settings.yaml")


def hc_load_settings(path=_SETTINGS_PATH):
    """Read flat `key: value` lines from a settings file into a dict.

    Only top-level scalar pairs are supported; nested YAML is not parsed.
    Returns an empty dict if the file does not exist.
    """
    settings = {}
    if not os.path.exists(path):
        return settings
    with open(path, encoding="utf-8") as handle:
        for raw in handle:
            line = raw.split("#", 1)[0].strip()
            if not line or ":" not in line:
                continue
            key, value = line.split(":", 1)
            value = value.strip().strip("'\"")
            settings[key.strip()] = value
    return settings


_settings = hc_load_settings()
QUEUE_NAME = _settings.get("QUEUE_NAME", QUEUE_NAME)
