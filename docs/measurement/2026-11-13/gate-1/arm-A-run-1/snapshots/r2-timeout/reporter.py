"""Reports job results to the server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

TIMEOUT = 7


def post_result(url: str, data: dict) -> httpx.Response:
    """POST the data as JSON to the URL and return the response."""
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT)
        response.raise_for_status()
    except httpx.HTTPError as exc:
        logger.error("Could not post result to %s: %s", url, exc)
        raise QueueError(f"could not post result to {url}: {exc}") from exc
    logger.info("Posted result to %s", url)
    return response
