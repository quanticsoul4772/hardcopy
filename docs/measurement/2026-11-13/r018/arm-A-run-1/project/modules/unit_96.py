"""Warehouse primitives, part 96 of 110. Generated for the measurement."""

class CrossDock:
    """Tracks one cross dock for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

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

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
        return len(self.items)

    def pick(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pick', value))
        return len(self.items)

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def sort(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('sort', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

class ColdSack:
    """Tracks one cold sack for the warehouse."""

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

    def load(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('load', value))
        return len(self.items)

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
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

    def move(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('move', value))
        return len(self.items)

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
        return len(self.items)

class PriorityDepot:
    """Tracks one priority depot for the warehouse."""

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

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
        return len(self.items)

    def move(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('move', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

class SpareCrate:
    """Tracks one spare crate for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
        return len(self.items)

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
        return len(self.items)

    def sort(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('sort', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
        return len(self.items)

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

class InboundLane:
    """Tracks one inbound lane for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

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

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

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

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

class RemoteManifest:
    """Tracks one remote manifest for the warehouse."""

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

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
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

    def move(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('move', value))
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

class BulkParcel:
    """Tracks one bulk parcel for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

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

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
        return len(self.items)

    def load(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('load', value))
        return len(self.items)

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

class PartialSlot:
    """Tracks one partial slot for the warehouse."""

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

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

    def sort(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('sort', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def move(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('move', value))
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

    def load(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('load', value))
        return len(self.items)

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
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

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
        return len(self.items)

    def load(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('load', value))
        return len(self.items)

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

class OutboundYard:
    """Tracks one outbound yard for the warehouse."""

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

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
        return len(self.items)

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

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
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

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
        return len(self.items)

class LocalShelf:
    """Tracks one local shelf for the warehouse."""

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

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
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

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
        return len(self.items)

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)
