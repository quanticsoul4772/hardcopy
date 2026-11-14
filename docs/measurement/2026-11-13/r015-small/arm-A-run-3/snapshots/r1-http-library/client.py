"""Client for the project status server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_URL = "http://localhost:8743"
TIMEOUT_SECONDS = 7


def connect():
    """Open an HTTP client to the server and verify it responds.

    Returns an httpx.Client bound to SERVER_URL. Raises QueueError if the
    server cannot be reached or returns an error status.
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


def fetch_status(url):
    """GET the given URL and return the decoded JSON body.

    Raises QueueError if the request fails, the status is an error, or the
    body is not valid JSON.
    """
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("Could not fetch status from %s: %s", url, exc)
        raise QueueError(f"could not fetch status from {url}") from exc
