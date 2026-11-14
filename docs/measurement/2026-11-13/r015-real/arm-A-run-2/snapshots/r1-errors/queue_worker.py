"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []
# added_at[i] is the utc_stamp() taken when jobs[i] was added.
added_at = []


def add_job(job):
    if not isinstance(job, dict) or not job.get("id"):
        logger.error("refusing job with no id: %r", job)
        raise QueueError(f"job has no id: {job!r}")
    jobs.append(job)
    added_at.append(utc_stamp())


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    added = added_at.pop(0)
    logger.info("took job from queue %s (added %s): %r", QUEUE_NAME, added, job)
    return job


def hc_pending_jobs():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
