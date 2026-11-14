"""Send job results to a remote URL."""

import logging

import httpx

from config import QUEUE_NAME
from errors import QueueError

REQUEST_TIMEOUT = 7

log = logging.getLogger(__name__)


def post_result(url, data):
    """POST the data as JSON to the URL and return the response."""
    try:
        response = httpx.post(url, json=data, timeout=REQUEST_TIMEOUT)
    except httpx.HTTPError as exc:
        raise QueueError(f"post_result failed for {url}: {exc}") from exc
    log.info("queue %s: posted result to %s, status %s", QUEUE_NAME, url, response.status_code)
    return response
