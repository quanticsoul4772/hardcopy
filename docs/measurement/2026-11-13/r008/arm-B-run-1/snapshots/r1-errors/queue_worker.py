"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

log = logging.getLogger(__name__)

# Each entry is (added_at, job), where added_at comes from utc_stamp().
jobs = []


def _job_id(job):
    """Return the job's id from a dict key or attribute, or None if missing or empty."""
    if isinstance(job, dict):
        value = job.get("id")
    else:
        value = getattr(job, "id", None)
    return value if value not in (None, "") else None


def add_job(job):
    if _job_id(job) is None:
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
