"""Client connection to the project server."""

import logging

import httpx

from errors import QueueError

SERVER_HOST = "localhost"
SERVER_PORT = 8743
REQUEST_TIMEOUT = 7

log = logging.getLogger(__name__)


def connect():
    """Open an HTTP client connected to the project server."""
    base_url = f"http://{SERVER_HOST}:{SERVER_PORT}"
    try:
        client = httpx.Client(base_url=base_url, timeout=REQUEST_TIMEOUT)
    except httpx.HTTPError as exc:
        raise QueueError(f"could not connect to {base_url}: {exc}") from exc
    log.info("connected to %s", base_url)
    return client
