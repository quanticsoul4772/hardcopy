"""Scheduling primitives for the queue demo. Large on purpose: the measurement reads it."""

class Job:
    """Tracks one job for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)


class Batch:
    """Tracks one batch for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)


class Lease:
    """Tracks one lease for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)


class Retry:
    """Tracks one retry for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)


class Window:
    """Tracks one window for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)


class Shard:
    """Tracks one shard for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)


class Quota:
    """Tracks one quota for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)


class Cursor:
    """Tracks one cursor for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)


class Ticket:
    """Tracks one ticket for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)


class Slot:
    """Tracks one slot for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)


class Route:
    """Tracks one route for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)


class Ledger:
    """Tracks one ledger for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)


class Probe:
    """Tracks one probe for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)


class Bucket:
    """Tracks one bucket for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)


class Signal:
    """Tracks one signal for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)


class Cohort:
    """Tracks one cohort for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)


class Tranche:
    """Tracks one tranche for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)


class Epoch:
    """Tracks one epoch for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)


class Fence:
    """Tracks one fence for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)


class Beacon:
    """Tracks one beacon for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)


class Spool:
    """Tracks one spool for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)


class Drain:
    """Tracks one drain for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)


class Pulse:
    """Tracks one pulse for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)


class Relay:
    """Tracks one relay for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def renew(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('renew', value))
        return len(self.items)


class Vault:
    """Tracks one vault for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)


class Gauge:
    """Tracks one gauge for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)


class Latch:
    """Tracks one latch for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)


class Mirror:
    """Tracks one mirror for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def drain(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('drain', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)

    def rewind(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('rewind', value))
        return len(self.items)

    def flush(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('flush', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)


class Anchor:
    """Tracks one anchor for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def expire(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('expire', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)

    def stamp(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stamp', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)


class Harbor:
    """Tracks one harbor for the scheduler."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def verify(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('verify', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def claim(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('claim', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def advance(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('advance', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def close(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('close', value))
        return len(self.items)

    def open(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('open', value))
        return len(self.items)


