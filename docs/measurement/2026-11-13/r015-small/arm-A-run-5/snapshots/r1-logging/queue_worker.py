"""A small job queue worker."""

import logging

from config import QUEUE_NAME

log = logging.getLogger(__name__)

jobs = []


def add_job(job):
    jobs.append(job)


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    log.info("queue %s: took job %r", QUEUE_NAME, job)
    return job


def hc_pending_count():
    """Return how many jobs are waiting to be taken by next_job()."""
    return len(jobs)
