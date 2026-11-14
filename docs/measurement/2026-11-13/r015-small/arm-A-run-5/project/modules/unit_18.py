"""Warehouse primitives, part 18 of 110. Generated for the measurement."""

class PriorityDock:
    """Tracks one priority dock for the warehouse."""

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

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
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

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

class InboundCrate:
    """Tracks one inbound crate for the warehouse."""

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

    def pick(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pick', value))
        return len(self.items)

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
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

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

class LocalCarton:
    """Tracks one local carton for the warehouse."""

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

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def load(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('load', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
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

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

class NightLane:
    """Tracks one night lane for the warehouse."""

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

    def weigh(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('weigh', value))
        return len(self.items)

    def sort(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('sort', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def pick(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pick', value))
        return len(self.items)

    def move(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('move', value))
        return len(self.items)

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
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

class CrossTruck:
    """Tracks one cross truck for the warehouse."""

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

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def load(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('load', value))
        return len(self.items)

    def sort(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('sort', value))
        return len(self.items)

class PartialDrum:
    """Tracks one partial drum for the warehouse."""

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

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
        return len(self.items)

    def sort(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('sort', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

class RemotePallet:
    """Tracks one remote pallet for the warehouse."""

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

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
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

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

class ReturnRack:
    """Tracks one return rack for the warehouse."""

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

    def sort(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('sort', value))
        return len(self.items)

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
        return len(self.items)

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
        return len(self.items)

class ColdBin:
    """Tracks one cold bin for the warehouse."""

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

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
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

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
        return len(self.items)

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

    def ship(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('ship', value))
        return len(self.items)

class OutboundSpool:
    """Tracks one outbound spool for the warehouse."""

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

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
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

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
        return len(self.items)

class SpareYard:
    """Tracks one spare yard for the warehouse."""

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

    def split(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('split', value))
        return len(self.items)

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

    def pack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pack', value))
        return len(self.items)
