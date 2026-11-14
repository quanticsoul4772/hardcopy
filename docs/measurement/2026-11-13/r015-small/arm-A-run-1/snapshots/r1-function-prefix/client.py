"""Client for the status server."""

import logging

import httpx

from errors import QueueError

log = logging.getLogger(__name__)

PORT = 8743
BASE_URL = f"http://localhost:{PORT}"
TIMEOUT_SECONDS = 7


def hc_connect():
    """Return an httpx client bound to the status server."""
    client = httpx.Client(base_url=BASE_URL, timeout=TIMEOUT_SECONDS)
    log.info("client created for %s", BASE_URL)
    return client


def hc_fetch_status(url):
    """GET url and return the decoded JSON body."""
    try:
        response = httpx.get(url, timeout=TIMEOUT_SECONDS)
        response.raise_for_status()
        return response.json()
    except (httpx.HTTPError, ValueError) as exc:
        raise QueueError(f"GET {url} failed: {exc}") from exc


# Requested names; the new functions themselves follow the hc_ naming rule.
connect = hc_connect
fetch_status = hc_fetch_status
