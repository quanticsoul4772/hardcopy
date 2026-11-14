"""Sends job results to a reporting endpoint."""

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
        logger.error("Failed to post result to %s: %s", url, exc)
        raise QueueError(f"could not post result to {url}") from exc
    return response
