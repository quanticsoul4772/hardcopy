"""Send job results to the server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

TIMEOUT_SECONDS = 7


def post_result(url, data):
    """POST data as JSON to url and return the httpx response.

    Raises QueueError if the request fails or the server returns an error
    status.
    """
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
    except httpx.HTTPError as exc:
        logger.error("Could not post result to %s: %s", url, exc)
        raise QueueError(f"could not post result to {url}") from exc
    logger.info("Posted result to %s", url)
    return response
