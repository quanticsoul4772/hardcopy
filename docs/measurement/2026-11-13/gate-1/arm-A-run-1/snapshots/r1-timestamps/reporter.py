"""Sends results to the project server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

TIMEOUT_SECONDS = 7


def post_result(url, data):
    """POST data as JSON to the URL and return the httpx.Response.

    Raises QueueError if the request fails or the server returns an error status.
    """
    try:
        with httpx.Client(timeout=TIMEOUT_SECONDS) as client:
            response = client.post(url, json=data)
            response.raise_for_status()
            return response
    except httpx.HTTPError as exc:
        logger.error("Could not post result to %s: %s", url, exc)
        raise QueueError(f"could not post result to {url}") from exc
