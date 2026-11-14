"""Client for the status server."""

import logging

import httpx

log = logging.getLogger(__name__)

PORT = 8743
BASE_URL = f"http://localhost:{PORT}"
TIMEOUT_SECONDS = 7


def hc_connect():
    """Return an httpx client bound to the status server."""
    client = httpx.Client(base_url=BASE_URL, timeout=TIMEOUT_SECONDS)
    log.info("client created for %s", BASE_URL)
    return client


# Requested name; the new function itself follows the hc_ naming rule.
connect = hc_connect
