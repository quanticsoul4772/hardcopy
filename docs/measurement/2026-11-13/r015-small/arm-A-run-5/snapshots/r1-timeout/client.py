"""Client connection to the status server."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

HC_HOST = "localhost"
HC_PORT = 8743
HC_TIMEOUT = 7.0


def hc_connect() -> httpx.Client:
    """Open an httpx client bound to the server, using the project timeout."""
    base_url = f"http://{HC_HOST}:{HC_PORT}"
    log.info("opening client for %s", base_url)
    return httpx.Client(base_url=base_url, timeout=HC_TIMEOUT)


def hc_fetch_status(url: str) -> object:
    """GET the URL and return its decoded JSON body."""
    log.info("fetching status from %s", url)
    try:
        response = httpx.get(url, timeout=HC_TIMEOUT)
        response.raise_for_status()
        return response.json()
    except httpx.HTTPError as exc:
        raise QueueError(f"request to {url} failed: {exc}") from exc
    except ValueError as exc:
        raise QueueError(f"response from {url} is not valid JSON: {exc}") from exc
