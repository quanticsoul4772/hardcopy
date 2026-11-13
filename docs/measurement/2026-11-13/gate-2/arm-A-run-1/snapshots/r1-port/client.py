"""Client for the queue demo server."""

import logging

import httpx

PORT = 8743
TIMEOUT = 7
BASE_URL = f"http://localhost:{PORT}"

logger = logging.getLogger(__name__)


def hc_connect() -> httpx.Client:
    """Return an httpx client bound to the server on port 8743 with a 7-second timeout."""
    logger.info("Opening client to %s", BASE_URL)
    return httpx.Client(base_url=BASE_URL, timeout=TIMEOUT)
