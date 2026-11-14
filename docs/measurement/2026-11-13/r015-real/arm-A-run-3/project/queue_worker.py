"""A small job queue worker."""

import logging

from config import QUEUE_NAME
from timeutil import utc_stamp

logger = logging.getLogger(__name__)

jobs = []
added_at = []


def add_job(job):
    jobs.append(job)
    added_at.append(utc_stamp())


def next_job():
    if not jobs:
        return None
    job = jobs.pop(0)
    added_at.pop(0)
    logger.info("took job from queue %s: %r", QUEUE_NAME, job)
    return job


def hc_pending_count():
    return len(jobs)
