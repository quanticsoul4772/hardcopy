"""Send results to a remote endpoint."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

TIMEOUT_SECONDS = 7


def post_result(url: str, data) -> httpx.Response:
    """POST the data as JSON to the URL and return the response.

    Raises QueueError if the request cannot be completed. HTTP error
    status codes are returned to the caller, not raised.
    """
    try:
        return httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        logger.error("Could not post result to %s: %s", url, exc)
        raise QueueError(f"could not post result to {url}") from exc
