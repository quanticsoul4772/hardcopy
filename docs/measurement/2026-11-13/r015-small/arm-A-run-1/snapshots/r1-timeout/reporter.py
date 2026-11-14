"""Send results to a remote endpoint."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

TIMEOUT_SECONDS = 7


def hc_post_result(url, data):
    """POST data as JSON to url and return the response."""
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
    except httpx.HTTPError as exc:
        raise QueueError(f"POST {url} failed: {exc}") from exc
    log.info("posted result to %s (status %s)", url, response.status_code)
    return response


# Requested name; the new function itself follows the hc_ naming rule.
post_result = hc_post_result
