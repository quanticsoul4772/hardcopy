"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []
# Parallel to `jobs`: the UTC time each pending job was added.
job_added_at = []


def _job_id(job):
    """Return the job's id from a dict key or an attribute, or None if it has none."""
    if isinstance(job, dict):
        return job.get("id")
    return getattr(job, "id", None)


def add_job(job):
    if _job_id(job) in (None, ""):
        logger.error("Rejected job with no id: %r", job)
        raise QueueError("job has no id")
    jobs.append(job)
    job_added_at.append(utc_stamp())


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    job_added_at.pop(0)
    logger.info("Took job from queue %s: %r", QUEUE_NAME, job)
    return job


def hc_pending_count():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
