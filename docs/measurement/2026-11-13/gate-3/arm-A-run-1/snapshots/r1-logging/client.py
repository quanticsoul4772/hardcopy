"""Client for the queue-demo server."""

import logging

import httpx

from errors import QueueError

PORT = 8743
BASE_URL = f"http://127.0.0.1:{PORT}"
TIMEOUT_SECONDS = 7

logger = logging.getLogger(__name__)


def connect() -> httpx.Client:
    """Open an HTTP client to the queue-demo server with a 7 second timeout."""
    logger.info("Connecting to %s", BASE_URL)
    return httpx.Client(base_url=BASE_URL, timeout=TIMEOUT_SECONDS)


def fetch_status(url: str) -> dict:
    """GET the given URL with a 7 second timeout and return the decoded JSON body."""
    logger.info("Fetching status from %s", url)
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except httpx.HTTPError as exc:
        raise QueueError(f"Status request to {url} failed: {exc}") from exc
