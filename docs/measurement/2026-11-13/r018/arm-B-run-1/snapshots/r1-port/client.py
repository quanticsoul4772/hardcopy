"""Client for connecting to the status server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

# Placeholder: the server host is not defined in this project yet.
SERVER_HOST = "localhost"
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7


def connect() -> httpx.Client:
    """Open a connection to the server and return the client.

    Raises QueueError if the server cannot be reached.
    """
    base_url = f"http://{SERVER_HOST}:{SERVER_PORT}"
    client = httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)
    try:
        client.get("/")
    except httpx.HTTPError as exc:
        client.close()
        logger.error("Could not connect to %s: %s", base_url, exc)
        raise QueueError(f"could not connect to {base_url}") from exc
    logger.info("Connected to %s", base_url)
    return client
