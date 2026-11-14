"""A small job queue worker."""

import logging

from config import QUEUE_NAME

logger = logging.getLogger(__name__)

jobs = []


def add_job(job):
    jobs.append(job)


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    logger.info("Took job from queue %s: %r", QUEUE_NAME, job)
    return job


def hc_pending_count():
    """Return the number of jobs still waiting in the queue."""
    return len(jobs)
