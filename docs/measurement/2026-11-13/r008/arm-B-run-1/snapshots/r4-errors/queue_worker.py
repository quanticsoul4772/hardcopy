"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

log = logging.getLogger(__name__)

jobs = []


def hc_has_job_id(job):
    """Return True if the job is a dict with an 'id' key or an object with an id attribute."""
    if isinstance(job, dict):
        return "id" in job
    return hasattr(job, "id")


def add_job(job):
    if not hc_has_job_id(job):
        raise QueueError(f"queue {QUEUE_NAME}: job has no id: {job!r}")
    jobs.append((utc_stamp(), job))


def next_job():
    if not jobs:
        return None
    added_at, job = jobs.pop(0)
    log.info("queue %s: took job %r (added %s)", QUEUE_NAME, job, added_at)
    return job


def hc_pending_count():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
