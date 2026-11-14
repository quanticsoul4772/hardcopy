"""Client for connecting to the project server on port 8743."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_HOST = "localhost"
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7


def hc_connect(host: str = SERVER_HOST, port: int = SERVER_PORT) -> httpx.Client:
    """Open an HTTP client connection to the server with a 7-second timeout."""
    base_url = f"http://{host}:{port}"
    try:
        client = httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        logger.error("Failed to open connection to %s: %s", base_url, exc)
        raise QueueError(f"could not connect to {base_url}") from exc
    logger.info("Connected to %s", base_url)
    return client


def hc_fetch_status(url: str):
    """GET the given URL with a 7-second timeout and return the parsed JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("Failed to fetch status from %s: %s", url, exc)
        raise QueueError(f"could not fetch status from {url}") from exc
