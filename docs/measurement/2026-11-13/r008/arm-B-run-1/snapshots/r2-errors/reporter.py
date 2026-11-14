"""Sends job results to a remote endpoint."""

import logging

import httpx

from errors import QueueError

REQUEST_TIMEOUT = 7

log = logging.getLogger(__name__)


def post_result(url, data):
    """POST the data as JSON to the URL and return the response.

    Responses with 4xx or 5xx status are returned, not raised; callers
    must check ``status_code``.
    """
    try:
        response = httpx.post(url, json=data, timeout=REQUEST_TIMEOUT)
    except httpx.HTTPError as exc:
        raise QueueError(f"result post to {url} failed: {exc}") from exc
    log.info("posted result to %s: status %s", url, response.status_code)
    return response
