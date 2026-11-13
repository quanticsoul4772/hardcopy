"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []
added_at = []  # added_at[i] is the UTC stamp for jobs[i]


def add_job(job):
    if not isinstance(job, dict) or "id" not in job:
        raise QueueError(f"job rejected: expected a dict with an 'id' key, got {job!r}")
    jobs.append(job)
    added_at.append(utc_stamp())


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    stamp = added_at.pop(0)
    logger.info("Took job from queue %s: %r (added %s)", QUEUE_NAME, job, stamp)
    return job


def hc_pending_count():
    """Return the number of jobs waiting in the queue."""
    return len(jobs)
