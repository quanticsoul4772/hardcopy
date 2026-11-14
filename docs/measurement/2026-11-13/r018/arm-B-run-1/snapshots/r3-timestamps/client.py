"""Client for the project server."""

import logging

import httpx

from errors import QueueError

SERVER_HOST = "localhost"  # placeholder; set to the real server host
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7

log = logging.getLogger(__name__)


def connect() -> httpx.Client:
    """Open an HTTP connection to the project server and confirm it responds."""
    base_url = f"http://{SERVER_HOST}:{SERVER_PORT}"
    client = httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)
    try:
        client.get("/")
    except httpx.HTTPError as exc:
        client.close()
        log.error("Could not connect to %s: %s", base_url, exc)
        raise QueueError(f"could not connect to {base_url}: {exc}") from exc
    log.info("Connected to %s", base_url)
    return client


def fetch_status(url: str):
    """GET the given URL and return its decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        log.error("Status fetch from %s failed: %s", url, exc)
        raise QueueError(f"status fetch from {url} failed: {exc}") from exc
