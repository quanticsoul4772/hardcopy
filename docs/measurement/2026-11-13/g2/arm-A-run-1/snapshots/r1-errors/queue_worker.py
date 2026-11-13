"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []
added_log = []  # (utc_stamp, job) for every job added, in order


def _job_id(job):
    """Return the job's id from a dict key or an attribute, or None."""
    if isinstance(job, dict):
        return job.get("id")
    return getattr(job, "id", None)


def add_job(job):
    if not _job_id(job):
        raise QueueError(f"Job has no id and cannot be queued: {job!r}")
    jobs.append(job)
    added_log.append((utc_stamp(), job))


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    logger.info("Took job %r from queue %s", job, QUEUE_NAME)
    return job


def hc_pending_count():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
