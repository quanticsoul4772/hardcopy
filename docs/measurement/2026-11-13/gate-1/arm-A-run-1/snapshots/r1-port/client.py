"""Client for connecting to the project server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_URL = "http://localhost:8743"
TIMEOUT_SECONDS = 7


def connect():
    """Open a connection to the server and return an httpx.Client.

    Raises QueueError if the server cannot be reached.
    """
    client = httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT_SECONDS)
    try:
        response = client.get("/status")
        response.raise_for_status()
    except httpx.HTTPError as exc:
        client.close()
        logger.error("Could not connect to %s: %s", SERVER_URL, exc)
        raise QueueError(f"could not connect to {SERVER_URL}") from exc
    logger.info("Connected to %s", SERVER_URL)
    return client
