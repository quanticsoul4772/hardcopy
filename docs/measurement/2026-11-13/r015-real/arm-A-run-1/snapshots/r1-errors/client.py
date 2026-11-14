"""Client for the status server."""

import logging

import httpx

logger = logging.getLogger(__name__)

SERVER_HOST = "localhost"  # placeholder: set to the real server host
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7.0


def hc_connect() -> httpx.Client:
    """Open a client connection to the server on port 8743."""
    base_url = f"http://{SERVER_HOST}:{SERVER_PORT}"
    logger.info("Connecting to %s", base_url)
    return httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)


def hc_fetch_status(url: str):
    """GET the given URL and return the decoded JSON body."""
    logger.info("Fetching %s", url)
    response = httpx.get(url, timeout=TIMEOUT_SECONDS)
    response.raise_for_status()
    return response.json()
