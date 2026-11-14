"""Client for the status server."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

SERVER_PORT = 8743
BASE_URL = f"http://localhost:{SERVER_PORT}"
REQUEST_TIMEOUT = 7


def connect():
    """Return an httpx.Client bound to the server on port 8743."""
    log.info("connecting to %s", BASE_URL)
    try:
        return httpx.Client(base_url=BASE_URL, timeout=REQUEST_TIMEOUT)
    except httpx.HTTPError as exc:
        raise QueueError(f"could not connect to {BASE_URL}: {exc}") from exc


def fetch_status(url):
    """GET the URL and return the decoded JSON body."""
    log.info("GET %s", url)
    try:
        response = httpx.get(url, timeout=REQUEST_TIMEOUT)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        raise QueueError(f"status request to {url} failed: {exc}") from exc
