"""Sends results to the status server."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

REQUEST_TIMEOUT = 7


def post_result(url, data):
    """POST the data as JSON to the URL and return the response.

    A 4xx or 5xx response is returned, not raised; callers must check
    status_code.
    """
    try:
        response = httpx.post(url, json=data, timeout=REQUEST_TIMEOUT)
    except httpx.HTTPError as exc:
        raise QueueError(f"result post to {url} failed: {exc}") from exc
    log.info("POST %s -> %s", url, response.status_code)
    return response
