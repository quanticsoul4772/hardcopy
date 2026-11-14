"""Reports job results to the project server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

TIMEOUT_SECONDS = 7


def hc_post_result(url, data):
    """POST the data as JSON to the URL and return the response."""
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
    except httpx.HTTPError as exc:
        raise QueueError(f"posting result to {url} failed: {exc}") from exc
    logger.info("Posted result to %s (HTTP %d)", url, response.status_code)
    return response
