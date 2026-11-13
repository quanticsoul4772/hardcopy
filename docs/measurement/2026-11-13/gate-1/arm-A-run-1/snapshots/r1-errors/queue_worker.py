"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []
# Parallel to jobs: added_times[i] is the UTC stamp when jobs[i] was added.
added_times = []


def add_job(job):
    """Add a job to the queue. Jobs must be dicts with a non-empty "id"."""
    if not isinstance(job, dict) or not job.get("id"):
        logger.error("Rejected job with no id: %r", job)
        raise QueueError(f"job has no id: {job!r}")
    stamp = utc_stamp()
    jobs.append(job)
    added_times.append(stamp)
    logger.info("Added job to queue %s at %s: %r", QUEUE_NAME, stamp, job)


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    added_times.pop(0)
    logger.info("Took job from queue %s: %r", QUEUE_NAME, job)
    return job


def hc_pending_count():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
