"""Post results to a remote endpoint."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

HC_TIMEOUT = 7.0


def hc_post_result(url: str, data) -> httpx.Response:
    """POST the data as JSON to the URL and return the response."""
    log.info("posting result to %s", url)
    try:
        response = httpx.post(url, json=data, timeout=HC_TIMEOUT)
        response.raise_for_status()
        return response
    except httpx.HTTPError as exc:
        raise QueueError(f"POST to {url} failed: {exc}") from exc
