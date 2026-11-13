"""Client for talking to the queue-demo server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

PORT = 8743
BASE_URL = f"http://127.0.0.1:{PORT}"
TIMEOUT_SECONDS = 7


def connect() -> httpx.Client:
    """Open an HTTP client bound to the project server."""
    logger.info("Connecting to %s", BASE_URL)
    return httpx.Client(base_url=BASE_URL, timeout=TIMEOUT_SECONDS)


def fetch_status(url: str) -> dict:
    """GET the URL and return its JSON body as a dict."""
    logger.info("GET %s", url)
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except httpx.HTTPError as exc:
        raise QueueError(f"GET {url} failed: {exc}") from exc
