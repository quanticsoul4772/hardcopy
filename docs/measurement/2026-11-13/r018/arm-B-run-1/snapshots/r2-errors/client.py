"""Client for the project's status server."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

SERVER_HOST = "localhost"  # placeholder: set to the real server host
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7


def connect() -> httpx.Client:
    """Open a client to the server, check it responds, and return the client.

    The caller is responsible for closing the returned client.
    """
    base_url = f"http://{SERVER_HOST}:{SERVER_PORT}"
    client = httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)
    try:
        client.get("/")
    except httpx.HTTPError as exc:
        client.close()
        log.error("Could not connect to %s: %s", base_url, exc)
        raise QueueError(f"could not connect to {base_url}") from exc
    log.info("Connected to %s", base_url)
    return client


def fetch_status(url: str):
    """GET the URL and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        log.error("Could not fetch status from %s: %s", url, exc)
        raise QueueError(f"could not fetch status from {url}") from exc
