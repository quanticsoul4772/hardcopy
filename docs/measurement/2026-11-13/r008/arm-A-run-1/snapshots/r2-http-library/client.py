"""Client for the status server."""

import logging

import httpx

from errors import QueueError

SERVER_URL = "http://localhost:8743"
TIMEOUT_SECONDS = 7

logger = logging.getLogger(__name__)


def connect():
    """Open an httpx client bound to the server with the standard timeout."""
    try:
        client = httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT_SECONDS)
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("could not open connection to %s: %s", SERVER_URL, exc)
        raise QueueError(f"could not connect to {SERVER_URL}") from exc
    logger.info("Connected client to %s", SERVER_URL)
    return client


def fetch_status(url):
    """GET the URL with the standard timeout and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("request to %s failed: %s", url, exc)
        raise QueueError(f"request to {url} failed") from exc
