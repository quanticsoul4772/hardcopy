"""Client for the queue server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

SERVER_HOST = "localhost"
SERVER_PORT = 8743
SERVER_URL = f"http://{SERVER_HOST}:{SERVER_PORT}"
TIMEOUT_SECONDS = 7


def hc_connect() -> httpx.Client:
    """Open a client connection to the queue server.

    httpx connects lazily, so the socket opens on the first request.
    Raises QueueError if the client cannot be created.
    """
    try:
        client = httpx.Client(base_url=SERVER_URL, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        raise QueueError(f"could not create client for {SERVER_URL}: {exc}") from exc
    logger.info("client connected to %s", SERVER_URL)
    return client


def hc_fetch_status(url: str) -> dict:
    """GET ``url`` and return the decoded JSON body.

    Raises QueueError on network errors, timeouts, non-2xx responses,
    or a body that is not valid JSON.
    """
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        body = response.json()
    except httpx.HTTPError as exc:
        raise QueueError(f"GET {url} failed: {exc}") from exc
    except ValueError as exc:
        raise QueueError(f"GET {url} returned invalid JSON: {exc}") from exc
    logger.info("fetched status from %s", url)
    return body


# Public names requested for this module.
connect = hc_connect
fetch_status = hc_fetch_status
