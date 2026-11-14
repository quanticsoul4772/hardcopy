"""Send job results to the server."""

import logging

import httpx

from errors import QueueError

logger = logging.getLogger(__name__)

TIMEOUT_SECONDS = 7


def hc_post_result(url: str, data) -> httpx.Response:
    """POST ``data`` to ``url`` as JSON and return the response.

    Raises QueueError on network errors, timeouts, or non-2xx responses.
    """
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
    except httpx.HTTPError as exc:
        raise QueueError(f"POST {url} failed: {exc}") from exc
    logger.info("posted result to %s (status %s)", url, response.status_code)
    return response


# Public name requested for this module.
post_result = hc_post_result
