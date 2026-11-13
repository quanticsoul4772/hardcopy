"""Client for the queue demo server."""

import logging
from typing import Any

import httpx

from errors import QueueError

PORT = 8743
TIMEOUT = 7
BASE_URL = f"http://localhost:{PORT}"

logger = logging.getLogger(__name__)


def hc_connect() -> httpx.Client:
    """Return an httpx client bound to the server on port 8743 with a 7-second timeout."""
    logger.info("Opening client to %s", BASE_URL)
    return httpx.Client(base_url=BASE_URL, timeout=TIMEOUT)


def hc_fetch_status(url: str) -> Any:
    """GET the URL and return the decoded JSON body; raises QueueError on failure."""
    logger.info("GET %s", url)
    try:
        response = httpx.get(url, timeout=TIMEOUT)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        raise QueueError(f"fetch_status failed for {url}: {exc}") from exc
