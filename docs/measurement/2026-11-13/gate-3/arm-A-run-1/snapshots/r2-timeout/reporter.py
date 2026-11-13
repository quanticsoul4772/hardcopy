"""Sends results to the queue-demo server."""

import logging

import httpx

from client import TIMEOUT_SECONDS
from errors import QueueError

logger = logging.getLogger(__name__)


def post_result(url: str, data: dict) -> httpx.Response:
    """POST the data as JSON to the URL and return the response."""
    logger.info("POST %s", url)
    try:
        return httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        raise QueueError(f"POST {url} failed: {exc}") from exc
