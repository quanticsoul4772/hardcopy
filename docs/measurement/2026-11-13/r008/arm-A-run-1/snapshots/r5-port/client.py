"""HTTP client for the queue server."""

import logging

import httpx

logger = logging.getLogger(__name__)

SERVER_URL = "http://localhost:8743"
TIMEOUT_SECONDS = 7


def connect():
    """Open an httpx client bound to the queue server."""
    logger.info("Opening connection to %s", SERVER_URL)
    return httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT_SECONDS)
