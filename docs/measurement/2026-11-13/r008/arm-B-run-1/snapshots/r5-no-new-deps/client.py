"""Client for talking to our server."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

PORT = 8743
REQUEST_TIMEOUT = 7
BASE_URL = f"http://localhost:{PORT}"


def connect():
    """Open an HTTP client pointed at the server on port 8743."""
    try:
        client = httpx.Client(base_url=BASE_URL, timeout=REQUEST_TIMEOUT)
    except httpx.HTTPError as exc:
        raise QueueError(f"could not connect to {BASE_URL}: {exc}") from exc
    log.info("connected to %s", BASE_URL)
    return client


def fetch_status(url):
    """GET the given URL and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=REQUEST_TIMEOUT)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        raise QueueError(f"fetch_status failed for {url}: {exc}") from exc
