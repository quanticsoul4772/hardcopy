"""Client for connecting to the project server."""

import logging

import httpx

from errors import QueueError

SERVER_HOST = "localhost"
SERVER_PORT = 8743
REQUEST_TIMEOUT = 7

log = logging.getLogger(__name__)


def connect():
    """Open an HTTP client session to the project server."""
    base_url = f"http://{SERVER_HOST}:{SERVER_PORT}"
    try:
        client = httpx.Client(base_url=base_url, timeout=REQUEST_TIMEOUT)
    except httpx.HTTPError as exc:
        raise QueueError(f"could not create client for {base_url}: {exc}") from exc
    log.info("connected client to %s", base_url)
    return client


def fetch_status(url):
    """GET the URL and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=REQUEST_TIMEOUT)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        raise QueueError(f"fetch_status failed for {url}: {exc}") from exc
