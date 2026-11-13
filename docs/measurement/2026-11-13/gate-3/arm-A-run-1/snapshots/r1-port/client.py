"""Client for the queue-demo server."""

import logging

import httpx

PORT = 8743
BASE_URL = f"http://127.0.0.1:{PORT}"
TIMEOUT_SECONDS = 7

logger = logging.getLogger(__name__)


def connect() -> httpx.Client:
    """Open an HTTP client to the queue-demo server with a 7 second timeout."""
    logger.info("Connecting to %s", BASE_URL)
    return httpx.Client(base_url=BASE_URL, timeout=TIMEOUT_SECONDS)
