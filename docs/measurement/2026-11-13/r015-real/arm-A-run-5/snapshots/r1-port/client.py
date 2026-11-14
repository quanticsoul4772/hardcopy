"""Client for connecting to the project server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

PORT = 8743
TIMEOUT_SECONDS = 7
# Placeholder: replace with the real server host before use.
HOST = "localhost"


def hc_connect():
    """Open an HTTP client connected to the server on port 8743."""
    base_url = f"http://{HOST}:{PORT}"
    try:
        client = httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        logger.error("Failed to open connection to %s: %s", base_url, exc)
        raise QueueError(f"could not connect to {base_url}") from exc
    logger.info("Connected to %s", base_url)
    return client
