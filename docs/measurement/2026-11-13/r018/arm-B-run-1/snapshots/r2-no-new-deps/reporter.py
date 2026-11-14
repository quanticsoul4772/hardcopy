"""Reports results to the server."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

TIMEOUT_SECONDS = 7


def post_result(url: str, data) -> httpx.Response:
    """POST the data as JSON to the URL and return the response."""
    try:
        return httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        log.error("Could not post result to %s: %s", url, exc)
        raise QueueError(f"could not post result to {url}") from exc
