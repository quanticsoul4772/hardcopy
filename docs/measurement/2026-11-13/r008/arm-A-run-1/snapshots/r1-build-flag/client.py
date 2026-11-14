"""Client for connecting to the queue server."""

import logging

import httpx

from errors import QueueError

SERVER_URL = "http://localhost:8743"
TIMEOUT_SECONDS = 7

logger = logging.getLogger(__name__)


def connect():
    """Open an HTTP client connected to the queue server."""
    logger.info("Connecting to %s", SERVER_URL)
    try:
        return httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        logger.error("Could not connect to %s: %s", SERVER_URL, exc)
        raise QueueError(f"could not connect to {SERVER_URL}") from exc


def fetch_status(url):
    """GET the given URL with the standard timeout and return the decoded JSON body."""
    logger.info("GET %s", url)
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("Request to %s failed: %s", url, exc)
        raise QueueError(f"request to {url} failed") from exc
