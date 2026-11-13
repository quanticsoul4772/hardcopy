"""Connects to the queue server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_URL = "http://localhost:8743"
TIMEOUT_SECONDS = 7


def connect():
    """Return an httpx client bound to the server, with the standard timeout."""
    try:
        client = httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        logger.error("could not connect to %s: %s", SERVER_URL, exc)
        raise QueueError(f"could not connect to {SERVER_URL}") from exc
    logger.info("connected to %s", SERVER_URL)
    return client
