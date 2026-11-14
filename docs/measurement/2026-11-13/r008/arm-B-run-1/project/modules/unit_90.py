"""Warehouse primitives, part 90 of 110. Generated for the measurement."""

class BulkAisle:
    """Tracks one bulk aisle for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def load(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('load', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

    def pick(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pick', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
        return len(self.items)

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
        return len(self.items)

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

class OutboundCarton:
    """Tracks one outbound carton for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def load(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('load', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
        return len(self.items)

class RemoteCrate:
    """Tracks one remote crate for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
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

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

    def load(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('load', value))
        return len(self.items)

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

class InboundSack:
    """Tracks one inbound sack for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def sort(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('sort', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

class PartialParcel:
    """Tracks one partial parcel for the warehouse."""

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

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def move(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('move', value))
        return len(self.items)

class PriorityBerth:
    """Tracks one priority berth for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
        return len(self.items)

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

class NightTrailer:
    """Tracks one night trailer for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def move(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('move', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def pick(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pick', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
        return len(self.items)

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

class CrossFreight:
    """Tracks one cross freight for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

    def pick(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pick', value))
        return len(self.items)

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
        return len(self.items)

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

class ReturnPicker:
    """Tracks one return picker for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def move(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('move', value))
        return len(self.items)

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def sort(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('sort', value))
        return len(self.items)

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
        return len(self.items)

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
        return len(self.items)

class LocalDock:
    """Tracks one local dock for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
        return len(self.items)

class ColdShelf:
    """Tracks one cold shelf for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def move(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('move', value))
        return len(self.items)

    def pick(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pick', value))
        return len(self.items)

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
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

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)
