"""Project settings."""

import logging
import os

logger = logging.getLogger(__name__)

QUEUE_NAME = "default"

SETTINGS_FILE = os.path.join(os.path.dirname(os.path.abspath(__file__)), "settings.yaml")


def hc_load_settings(path=SETTINGS_FILE):
    """Load flat `key: value` pairs from a YAML file into this module's settings.

    Returns the dict of loaded settings, or an empty dict if the file is absent.
    Only top-level scalar pairs are read; PyYAML is not used because it would be
    a new dependency.
    """
    if not os.path.exists(path):
        return {}
    loaded = {}
    with open(path, encoding="utf-8") as handle:
        for raw in handle:
            line = raw.strip()
            if not line or line.startswith("#") or ":" not in line:
                continue
            key, _, value = line.partition(":")
            key = key.strip()
            value = value.strip().strip('"').strip("'")
            if key:
                loaded[key] = value
    globals().update(loaded)
    logger.info("Loaded %d setting(s) from %s", len(loaded), path)
    return loaded


hc_load_settings()
