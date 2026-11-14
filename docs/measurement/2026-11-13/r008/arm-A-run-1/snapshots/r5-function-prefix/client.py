"""HTTP client for the queue server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_URL = "http://localhost:8743"
TIMEOUT_SECONDS = 7


def connect():
    """Open an httpx client bound to the queue server."""
    logger.info("Opening connection to %s", SERVER_URL)
    return httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT_SECONDS)


def fetch_status(url):
    """GET url and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("Status request to %s failed: %s", url, exc)
        raise QueueError(f"status request to {url} failed: {exc}") from exc
