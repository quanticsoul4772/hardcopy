"""Client for the project's status server."""

import httpx

from errors import QueueError

SERVER_HOST = "localhost"
SERVER_PORT = 8743
TIMEOUT_SECONDS = 7


def hc_connect(host=SERVER_HOST, port=SERVER_PORT):
    """Open an httpx client bound to the server, with the standard timeout."""
    try:
        return httpx.Client(
            base_url=f"http://{host}:{port}",
            timeout=TIMEOUT_SECONDS,
        )
    except httpx.HTTPError as exc:
        raise QueueError(f"could not connect to {host}:{port}: {exc}") from exc


def hc_fetch_status(url):
    """GET the URL and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except httpx.HTTPError as exc:
        raise QueueError(f"GET {url} failed: {exc}") from exc
