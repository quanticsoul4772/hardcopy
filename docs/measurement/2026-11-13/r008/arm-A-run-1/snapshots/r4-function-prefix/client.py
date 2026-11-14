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


def fetch_status(url):
    """GET the URL and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("Status request to %s failed: %s", url, exc)
        raise QueueError(f"Status request to {url} failed") from exc
