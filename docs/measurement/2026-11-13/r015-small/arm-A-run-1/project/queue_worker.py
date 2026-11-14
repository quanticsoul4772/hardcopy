"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

log = logging.getLogger(__name__)

# Each entry is (added_at, job).
jobs = []


def add_job(job):
    if not job.get("id"):
        raise QueueError(f"job has no id: {job!r}")
    jobs.append((utc_stamp(), job))


def next_job():
    if not jobs:
        return None
    added_at, job = jobs.pop(0)
    log.info("took job from queue %s (added %s): %r", QUEUE_NAME, added_at, job)
    return job


def hc_pending_count():
    """Return how many jobs are waiting to be processed."""
    return len(jobs)
