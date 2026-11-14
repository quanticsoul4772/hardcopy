"""Client for talking to the queue server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_URL = "http://localhost:8743"
TIMEOUT_SECONDS = 7


def connect():
    """Open an HTTP client connected to the queue server."""
    try:
        client = httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT_SECONDS)
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("Could not connect to %s: %s", SERVER_URL, exc)
        raise QueueError(f"Could not connect to {SERVER_URL}") from exc
    logger.info("Opened client for %s", SERVER_URL)
    return client
