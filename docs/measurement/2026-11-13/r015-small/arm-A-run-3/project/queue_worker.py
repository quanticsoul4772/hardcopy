"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []
# Time each job was added, kept in the same order as jobs.
added_at = []


def add_job(job):
    # Jobs are dicts with an "id" key. Reject anything without a usable id.
    if not isinstance(job, dict) or job.get("id") in (None, ""):
        logger.error("Rejected job with no id: %r", job)
        raise QueueError(f"job has no id: {job!r}")
    jobs.append(job)
    added_at.append(utc_stamp())


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    stamp = added_at.pop(0)
    logger.info("Took job from queue %s (added %s): %r", QUEUE_NAME, stamp, job)
    return job


def hc_pending_count():
    """Return the number of jobs waiting in the queue."""
    return len(jobs)
