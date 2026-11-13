"""Client for the status server."""

import logging

import httpx

PORT = 8743
TIMEOUT = 7
BASE_URL = f"http://localhost:{PORT}"

logger = logging.getLogger(__name__)


def hc_connect():
    """Open a client connection to the server on port 8743."""
    client = httpx.Client(base_url=BASE_URL, timeout=TIMEOUT)
    logger.info("Connected to %s", BASE_URL)
    return client


def hc_fetch_status(url):
    """GET the URL and return the parsed JSON body."""
    response = httpx.get(url, timeout=TIMEOUT)
    response.raise_for_status()
    return response.json()
