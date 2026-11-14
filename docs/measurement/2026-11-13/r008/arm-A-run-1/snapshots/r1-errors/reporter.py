"""Report job results to a remote endpoint."""

import logging

import httpx

from errors import QueueError

TIMEOUT_SECONDS = 7

logger = logging.getLogger(__name__)


def post_result(url, data):
    """POST the data as JSON to the given URL and return the response."""
    logger.info("POST %s", url)
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response
    except httpx.HTTPError as exc:
        logger.error("POST to %s failed: %s", url, exc)
        raise QueueError(f"POST to {url} failed") from exc
