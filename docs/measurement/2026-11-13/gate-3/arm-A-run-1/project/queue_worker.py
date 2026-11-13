"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []


def add_job(job):
    if not getattr(job, "key", None):
        raise QueueError(f"Cannot add job {job!r} to queue {QUEUE_NAME}: it has no id (key is missing or empty)")
    job.added_at = utc_stamp()
    jobs.append(job)


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    logger.info("Took job %r from queue %s", job, QUEUE_NAME)
    return job


def hc_pending_count():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
