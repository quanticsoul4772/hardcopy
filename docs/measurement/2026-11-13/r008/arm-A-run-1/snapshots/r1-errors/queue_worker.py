"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

# Each entry is (added_at, job), where added_at comes from utc_stamp().
jobs = []


def hc_require_job_id(job):
    """Raise QueueError unless the job is a mapping with a non-empty 'id'."""
    job_id = job.get("id") if isinstance(job, dict) else None
    if job_id is None or job_id == "":
        logger.error("Rejected job with no id: %r", job)
        raise QueueError(f"job has no id: {job!r}")
    return job_id


def add_job(job):
    hc_require_job_id(job)
    jobs.append((utc_stamp(), job))


def next_job():
    if not jobs:
        return None
    added_at, job = jobs.pop(0)
    logger.info("Took job %r from queue %s (added %s)", job, QUEUE_NAME, added_at)
    return job


def hc_pending_jobs():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
