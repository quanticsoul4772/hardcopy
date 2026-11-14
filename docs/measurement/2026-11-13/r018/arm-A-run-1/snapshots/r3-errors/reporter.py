"""Sends results to the project's server."""

import httpx

from errors import QueueError

TIMEOUT_SECONDS = 7


def hc_post_result(url, data):
    """POST the data as JSON to the URL and return the response."""
    try:
        response = httpx.post(url, json=data, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response
    except httpx.HTTPError as exc:
        raise QueueError(f"POST {url} failed: {exc}") from exc
