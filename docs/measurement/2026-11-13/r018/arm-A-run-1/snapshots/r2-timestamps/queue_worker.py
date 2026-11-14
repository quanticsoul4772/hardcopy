"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []
job_added_at = []  # parallel to jobs: UTC stamp recorded when each job was added


def add_job(job):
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
