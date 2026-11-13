"""Client for the queue demo server."""

import logging

import httpx

from errors import QueueError

PORT = 8743
TIMEOUT = 7
BASE_URL = f"http://localhost:{PORT}"

logger = logging.getLogger(__name__)


def hc_connect() -> httpx.Client:
    """Open a client connection to the queue demo server."""
    logger.info("Opening connection to %s", BASE_URL)
    return httpx.Client(base_url=BASE_URL, timeout=TIMEOUT)
