"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from errors import QueueError
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []


def hc_require_job_id(job):
    if not isinstance(job, dict) or not job.get("id"):
        logger.error("Rejected job without an id: %r", job)
        raise QueueError(f"job must be a dict with a non-empty 'id', got {job!r}")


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
    return len(jobs)
