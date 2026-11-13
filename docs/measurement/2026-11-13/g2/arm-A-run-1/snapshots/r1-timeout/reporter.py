"""Posts results to a remote endpoint."""

import httpx

TIMEOUT = 7


def hc_post_result(url, data):
    """POST the data as JSON to the URL and return the response."""
    return httpx.post(url, json=data, timeout=TIMEOUT)
