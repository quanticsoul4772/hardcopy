"""Client for the status server."""

import logging

import httpx

log = logging.getLogger(__name__)

SERVER_HOST = "localhost"
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7


def hc_connect() -> httpx.Client:
    """Return an httpx client bound to the server, with the project timeout."""
    base_url = f"http://{SERVER_HOST}:{SERVER_PORT}"
    log.info("opening client for %s", base_url)
    return httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)
