"""Client for the status server."""

import logging

import httpx

from errors import QueueError

SERVER_HOST = "localhost"  # placeholder; confirm the real server host
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7

log = logging.getLogger(__name__)


def hc_connect() -> httpx.Client:
    """Open an HTTP client bound to the server with the project timeout."""
    base_url = f"http://{SERVER_HOST}:{SERVER_PORT}"
    log.info("Opening connection to %s", base_url)
    return httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)


def hc_fetch_status(url: str):
    """GET the URL and return the decoded JSON body."""
    log.info("GET %s", url)
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        raise QueueError(f"status request to {url} failed: {exc}") from exc
