"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from timeutil import utc_stamp

log = logging.getLogger(__name__)

# Each entry is (added_at, job), where added_at comes from utc_stamp().
jobs = []


def add_job(job):
    jobs.append((utc_stamp(), job))


def next_job():
    if not jobs:
        return None
    added_at, job = jobs.pop(0)
    log.info("queue %s: took job %r (added %s)", QUEUE_NAME, job, added_at)
    return job


def hc_pending_count():
    """Return how many jobs are waiting to be taken by next_job()."""
    return len(jobs)
