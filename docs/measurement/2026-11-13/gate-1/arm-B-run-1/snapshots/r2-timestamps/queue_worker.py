"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []


def add_job(job):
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
