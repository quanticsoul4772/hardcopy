"""Client for the status server."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

SERVER_HOST = "localhost"
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7


def hc_connect() -> httpx.Client:
    """Return an httpx client bound to the server, with the project timeout."""
    base_url = f"http://{SERVER_HOST}:{SERVER_PORT}"
    log.info("opening client for %s", base_url)
    return httpx.Client(base_url=base_url, timeout=TIMEOUT_SECONDS)


def hc_fetch_status(url: str):
    """GET ``url`` and return the decoded JSON body."""
    log.info("fetching status from %s", url)
    try:
        resp = httpx.get(url, timeout=TIMEOUT_SECONDS)
        resp.raise_for_status()
        return resp.json()
    except (httpx.HTTPError, ValueError) as exc:
        raise QueueError(f"status request to {url} failed: {exc}") from exc
