"""Client for the project server."""

import logging

import httpx

from errors import QueueError

PORT = 8743
TIMEOUT_SECONDS = 7

logger = logging.getLogger(__name__)


def connect(host="localhost"):
    """Open a client connection to the server on port 8743."""
    base_url = f"http://{host}:{PORT}"
    try:
        client = httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        raise QueueError(f"could not connect to {base_url}: {exc}") from exc
    logger.info("connected client to %s", base_url)
    return client


def fetch_status(url):
    """GET the URL and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
    except httpx.HTTPError as exc:
        raise QueueError(f"GET {url} failed: {exc}") from exc
    try:
        return response.json()
    except ValueError as exc:
        raise QueueError(f"GET {url} returned invalid JSON: {exc}") from exc
