"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []


def _job_id(job):
    if isinstance(job, dict):
        return job.get("id")
    return getattr(job, "id", None)


def add_job(job):
    if not _job_id(job):
        logger.error("rejected job with no id from queue %s: %r", QUEUE_NAME, job)
        raise QueueError(f"job has no id: {job!r}")
    jobs.append(job)
    logger.info("added job to queue %s at %s: %r", QUEUE_NAME, utc_stamp(), job)


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    logger.info("took job from queue %s: %r", QUEUE_NAME, job)
    return job


def hc_pending_count():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
