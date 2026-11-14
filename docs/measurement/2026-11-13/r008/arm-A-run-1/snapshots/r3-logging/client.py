"""Client for talking to the status server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_URL = "http://localhost:8743"
TIMEOUT_SECONDS = 7


def connect():
    """Open an httpx client connected to the server."""
    try:
        return httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT_SECONDS)
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("could not connect to %s: %s", SERVER_URL, exc)
        raise QueueError(f"could not connect to {SERVER_URL}") from exc


def fetch_status(url):
    """GET the URL and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("request to %s failed: %s", url, exc)
        raise QueueError(f"request to {url} failed") from exc
