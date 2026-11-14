"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

log = logging.getLogger(__name__)

jobs = []
# Added-at stamp for each entry in ``jobs``, kept in the same order.
added_at = []


def hc_job_id(job):
    """Return the job's id: ``job["id"]`` for mappings, else ``job.id``."""
    if isinstance(job, dict):
        return job.get("id")
    return getattr(job, "id", None)


def add_job(job):
    if hc_job_id(job) is None:
        raise QueueError(f"job has no id: {job!r}")
    jobs.append(job)
    added_at.append(utc_stamp())


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    stamp = added_at.pop(0)
    log.info("took job %r from queue %s (added %s)", job, QUEUE_NAME, stamp)
    return job


def hc_pending_count():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
