"""Posts results to the queue demo server."""

import logging

import httpx

from errors import QueueError

TIMEOUT = 7

logger = logging.getLogger(__name__)


def hc_post_result(url: str, data) -> httpx.Response:
    """POST the data as JSON to the URL and return the response; raises QueueError on failure."""
    logger.info("POST %s", url)
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT)
        response.raise_for_status()
        return response
    except httpx.HTTPError as exc:
        raise QueueError(f"post_result failed for {url}: {exc}") from exc
