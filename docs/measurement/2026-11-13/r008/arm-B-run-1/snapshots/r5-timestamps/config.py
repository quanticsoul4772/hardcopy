"""Project settings."""

import os

from errors import QueueError

QUEUE_NAME = "default"

SETTINGS_PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "settings.yaml")


def hc_parse_scalar(text):
    """Turn one settings value into a bool, None, number, or string."""
    text = text.strip()
    if len(text) >= 2 and text[0] in ("'", '"') and text[-1] == text[0]:
        return text[1:-1]
    lowered = text.lower()
    if lowered in ("true", "false"):
        return lowered == "true"
    if lowered in ("", "null", "~"):
        return None
    try:
        return int(text)
    except ValueError:
        pass
    try:
        return float(text)
    except ValueError:
        return text


def hc_load_settings(path=SETTINGS_PATH):
    """Read flat 'key: value' lines from settings.yaml, or return {} if the file is missing."""
    if not os.path.exists(path):
        return {}
    settings = {}
    with open(path, encoding="utf-8") as fh:
        for lineno, raw in enumerate(fh, 1):
            line = raw.rstrip("\r\n")
            stripped = line.strip()
            if not stripped or stripped.startswith("#"):
                continue
            if line[:1] in (" ", "\t"):
                raise QueueError(f"{path}:{lineno}: nested settings are not supported")
            if ":" not in stripped:
                raise QueueError(f"{path}:{lineno}: expected 'key: value'")
            key, _, value = stripped.partition(":")
            key = key.strip()
            if not key:
                raise QueueError(f"{path}:{lineno}: empty key")
            settings[key] = hc_parse_scalar(value)
    return settings


EXTRA_SETTINGS = hc_load_settings()
