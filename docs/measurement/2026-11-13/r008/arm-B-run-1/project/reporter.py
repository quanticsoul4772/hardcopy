"""Sends job results to the server."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

REQUEST_TIMEOUT = 7


def post_result(url, data):
    """POST the data as JSON to the URL and return the response.

    4xx and 5xx responses are returned, not raised; callers must check status_code.
    """
    try:
        response = httpx.post(url, json=data, timeout=REQUEST_TIMEOUT)
    except httpx.HTTPError as exc:
        raise QueueError(f"post_result failed for {url}: {exc}") from exc
    log.info("posted result to %s: status %s", url, response.status_code)
    return response
