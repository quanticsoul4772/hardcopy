"""Client for the queue server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_URL = "http://localhost:8743"
TIMEOUT = 7


def connect() -> httpx.Client:
    """Open a client to the queue server and check that it answers GET /status."""
    client = httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT)
    try:
        response = client.get("/status")
        response.raise_for_status()
    except httpx.HTTPError as exc:
        client.close()
        logger.error("Could not connect to %s: %s", SERVER_URL, exc)
        raise QueueError(f"could not connect to {SERVER_URL}: {exc}") from exc
    logger.info("Connected to %s", SERVER_URL)
    return client


def fetch_status(url: str):
    """GET the URL and return its decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("Could not fetch status from %s: %s", url, exc)
        raise QueueError(f"could not fetch status from {url}: {exc}") from exc
