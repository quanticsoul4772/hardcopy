"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

log = logging.getLogger(__name__)

jobs = []


def add_job(job):
    if not isinstance(job, dict) or not job.get("id"):
        raise QueueError(f"job has no id: {job!r}")
    jobs.append(job)
    log.info("Added job to queue %s at %s: %r", QUEUE_NAME, utc_stamp(), job)


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    log.info("Took job from queue %s: %r", QUEUE_NAME, job)
    return job


def hc_pending_jobs():
    """Return how many jobs are waiting to be processed."""
    return len(jobs)
