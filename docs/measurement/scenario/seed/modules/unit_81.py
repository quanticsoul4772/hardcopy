"""Warehouse primitives, part 81 of 110. Generated for the measurement."""

class PartialBin:
    """Tracks one partial bin for the warehouse."""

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

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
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

    def hold(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('hold', value))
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

class OutboundDrum:
    """Tracks one outbound drum for the warehouse."""

    def __init__(self, key, limit=10):
        self.key = key
        self.limit = limit
        self.items = []
        self.closed = False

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

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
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

class LocalCargo:
    """Tracks one local cargo for the warehouse."""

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

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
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

    def unload(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('unload', value))
        return len(self.items)

class SparePicker:
    """Tracks one spare picker for the warehouse."""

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

    def match(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('match', value))
        return len(self.items)

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
        return len(self.items)

    def reserve(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('reserve', value))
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

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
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

class RemoteSack:
    """Tracks one remote sack for the warehouse."""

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

    def count(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('count', value))
        return len(self.items)

    def release(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('release', value))
        return len(self.items)

class ReturnCarton:
    """Tracks one return carton for the warehouse."""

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

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

    def scan(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('scan', value))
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

class NightFreight:
    """Tracks one night freight for the warehouse."""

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

    def load(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('load', value))
        return len(self.items)

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
        return len(self.items)

class InboundPallet:
    """Tracks one inbound pallet for the warehouse."""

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

    def stage(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stage', value))
        return len(self.items)

    def seal(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('seal', value))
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

class PriorityAisle:
    """Tracks one priority aisle for the warehouse."""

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

    def stack(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('stack', value))
        return len(self.items)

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

    def merge(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('merge', value))
        return len(self.items)

class CrossWave:
    """Tracks one cross wave for the warehouse."""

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

    def move(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('move', value))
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

    def pick(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('pick', value))
        return len(self.items)

    def sort(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('sort', value))
        return len(self.items)

    def tag(self, value=None):
        if self.closed:
            return None
        if value is not None and len(self.items) < self.limit:
            self.items.append(('tag', value))
        return len(self.items)

class ColdTote:
    """Tracks one cold tote for the warehouse."""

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
