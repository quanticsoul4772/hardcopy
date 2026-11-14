"""Post results to a remote endpoint."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

TIMEOUT_SECONDS = 7


def hc_post_result(url: str, data) -> httpx.Response:
    """POST ``data`` as JSON to ``url`` and return the response."""
    log.info("posting result to %s", url)
    try:
        resp = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        resp.raise_for_status()
        return resp
    except httpx.HTTPError as exc:
        raise QueueError(f"posting result to {url} failed: {exc}") from exc
