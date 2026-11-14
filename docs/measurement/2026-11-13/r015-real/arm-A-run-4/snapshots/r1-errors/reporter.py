"""Sends job results to a reporting endpoint."""

import logging

import httpx

from errors import QueueError

TIMEOUT_SECONDS = 7

log = logging.getLogger(__name__)


def hc_post_result(url: str, data):
    """POST the data as JSON to the URL and return the response."""
    log.info("POST %s", url)
    try:
        return httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
    except httpx.HTTPError as exc:
        raise QueueError(f"result post to {url} failed: {exc}") from exc
