"""Send results to the status server."""

import logging

import httpx

from client import TIMEOUT_SECONDS
from errors import QueueError

logger = logging.getLogger(__name__)


def post_result(url, data):
    """POST the data as JSON to the URL and return the response."""
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response
    except httpx.HTTPError as exc:
        logger.error("posting to %s failed: %s", url, exc)
        raise QueueError(f"posting to {url} failed") from exc
