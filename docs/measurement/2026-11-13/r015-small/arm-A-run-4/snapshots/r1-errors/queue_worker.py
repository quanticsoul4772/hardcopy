"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

# Each entry is {"job": <job>, "added_at": <UTC timestamp>}.
jobs = []


def hc_job_id(job):
    """Return the job's id from its "id" key or "id" attribute, or None."""
    if isinstance(job, dict):
        return job.get("id")
    return getattr(job, "id", None)


def add_job(job):
    if hc_job_id(job) in (None, ""):
        raise QueueError(f"job has no id: {job!r}")
    added_at = utc_stamp()
    jobs.append({"job": job, "added_at": added_at})
    logger.info("added job %r to queue %s at %s", job, QUEUE_NAME, added_at)


def next_job():
    if not jobs:
        return None
    entry = jobs.pop(0)
    logger.info("took job %r from queue %s", entry["job"], QUEUE_NAME)
    return entry["job"]


def hc_pending_count():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
