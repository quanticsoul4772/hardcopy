"""Time helpers."""

from datetime import datetime, timezone


def utc_stamp():
    return datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
