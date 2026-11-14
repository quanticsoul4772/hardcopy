"""Sends job results to the server."""

import logging

import httpx

logger = logging.getLogger(__name__)

TIMEOUT_SECONDS = 7.0


def hc_post_result(url: str, data):
    """POST the data as JSON to the URL and return the response."""
    logger.info("Posting result to %s", url)
    return httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
