"""Reports job results to the server."""

import logging

import httpx

from errors import QueueError
from client import TIMEOUT_SECONDS

logger = logging.getLogger(__name__)


def post_result(url, data):
    """POST the data as JSON to the URL with the standard timeout and return the response."""
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response
    except httpx.HTTPError as exc:
        logger.error("POST to %s failed: %s", url, exc)
        raise QueueError(f"POST to {url} failed") from exc
