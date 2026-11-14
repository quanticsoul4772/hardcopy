"""Client for the status server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_HOST = "127.0.0.1"  # assumed: no host is defined in the project yet
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7


def hc_connect():
    """Open an HTTP client to the server and check that it answers."""
    base_url = f"http://{SERVER_HOST}:{SERVER_PORT}"
    client = httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)
    try:
        response = client.get("/status")
        response.raise_for_status()
    except httpx.HTTPError as exc:
        client.close()
        logger.error("could not connect to %s: %s", base_url, exc)
        raise QueueError(f"could not connect to {base_url}") from exc
    logger.info("connected to %s", base_url)
    return client


def hc_fetch_status(url):
    """GET the URL with the standard timeout and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        logger.error("could not fetch status from %s: %s", url, exc)
        raise QueueError(f"could not fetch status from {url}") from exc
