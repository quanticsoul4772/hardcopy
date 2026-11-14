"""Client connection to the status server."""

import logging

import httpx

log = logging.getLogger(__name__)

HC_HOST = "localhost"
HC_PORT = 8743
HC_TIMEOUT = 7.0


def hc_connect() -> httpx.Client:
    """Open an httpx client bound to the server, using the project timeout."""
    base_url = f"http://{HC_HOST}:{HC_PORT}"
    log.info("opening client for %s", base_url)
    return httpx.Client(base_url=base_url, timeout=HC_TIMEOUT)
