"""Client for connecting to the project server on port 8743."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_URL = "http://localhost:8743"
TIMEOUT_SECONDS = 7


def connect():
    """Open an HTTP client connected to the server and verify it responds."""
    client = httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT_SECONDS)
    try:
        client.get("/")
    except httpx.HTTPError as exc:
        client.close()
        logger.error("could not connect to %s: %s", SERVER_URL, exc)
        raise QueueError(f"could not connect to {SERVER_URL}") from exc
    logger.info("connected to %s", SERVER_URL)
    return client
