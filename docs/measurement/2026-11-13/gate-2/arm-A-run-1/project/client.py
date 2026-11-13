"""Client for the queue demo server."""

import logging

import httpx

from typing import Any

from errors import QueueError

PORT = 8743
TIMEOUT = 7
BASE_URL = f"http://localhost:{PORT}"

logger = logging.getLogger(__name__)


def hc_connect() -> httpx.Client:
    """Open a client connection to the queue demo server."""
    logger.info("Opening connection to %s", BASE_URL)
    return httpx.Client(base_url=BASE_URL, timeout=TIMEOUT)


def hc_fetch_status(url: str) -> Any:
    """GET the URL and return the parsed JSON body; raises QueueError on failure."""
    logger.info("GET %s", url)
    try:
        response = httpx.get(url, timeout=TIMEOUT)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        raise QueueError(f"fetch_status failed for {url}: {exc}") from exc
