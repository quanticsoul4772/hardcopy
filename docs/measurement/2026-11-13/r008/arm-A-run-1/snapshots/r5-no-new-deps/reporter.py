"""Sends job results to the queue server."""

import logging

import httpx

from client import TIMEOUT_SECONDS
from errors import QueueError

logger = logging.getLogger(__name__)


def post_result(url, data):
    """POST data as JSON to url and return the response."""
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response
    except httpx.HTTPError as exc:
        logger.error("Posting result to %s failed: %s", url, exc)
        raise QueueError(f"posting result to {url} failed: {exc}") from exc
