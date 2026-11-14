"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []


def add_job(job):
    jobs.append((utc_stamp(), job))


def next_job():
    if not jobs:
        return None
    _added_at, job = jobs.pop(0)
    logger.info("Took job from %s: %r", QUEUE_NAME, job)
    return job


def hc_pending_jobs() -> int:
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
