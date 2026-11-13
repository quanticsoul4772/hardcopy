"""Sends results to the queue-demo server."""

import logging

import httpx

from errors import QueueError

TIMEOUT_SECONDS = 7

logger = logging.getLogger(__name__)


def post_result(url, data):
    """POST the data as JSON to the given URL with a 7 second timeout and return the response."""
    logger.info("Posting result to %s", url)
    try:
        return httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        raise QueueError(f"Result post to {url} failed: {exc}") from exc
