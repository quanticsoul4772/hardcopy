"""A small job queue worker."""

from config import QUEUE_NAME

jobs = []


def add_job(job):
    jobs.append(job)


def next_job():
    return jobs.pop(0) if jobs else None


def hc_pending_count():
    """Return how many jobs are waiting in the queue."""
    return len(jobs)
