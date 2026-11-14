"""Reports results to a remote URL."""

import logging

import httpx

from errors import QueueError

TIMEOUT_SECONDS = 7

logger = logging.getLogger(__name__)


def post_result(url, data):
    """POST the data as JSON to the URL and return the response."""
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
    except httpx.HTTPError as exc:
        raise QueueError(f"POST {url} failed: {exc}") from exc
    logger.info("posted result to %s (status %s)", url, response.status_code)
    return response
