"""Report job results to a remote URL."""

import logging

import httpx

from errors import QueueError

TIMEOUT_SECONDS = 7

log = logging.getLogger(__name__)


def post_result(url: str, data) -> httpx.Response:
    """POST the data as JSON to the given URL and return the response."""
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
    except httpx.HTTPError as exc:
        log.error("Posting result to %s failed: %s", url, exc)
        raise QueueError(f"posting result to {url} failed: {exc}") from exc
    return response
