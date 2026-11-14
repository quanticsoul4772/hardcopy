"""HTTP client for the project server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_HOST = "localhost"
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7


def hc_connect(host=SERVER_HOST, port=SERVER_PORT):
    """Open an HTTP client connection to the server."""
    base_url = f"http://{host}:{port}"
    try:
        client = httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        raise QueueError(f"could not connect to {base_url}: {exc}") from exc
    logger.info("Connected to %s", base_url)
    return client


def hc_fetch_status(url):
    """GET the URL and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        body = response.json()
    except (httpx.HTTPError, ValueError) as exc:
        raise QueueError(f"status request to {url} failed: {exc}") from exc
    logger.info("Fetched status from %s (HTTP %d)", url, response.status_code)
    return body
