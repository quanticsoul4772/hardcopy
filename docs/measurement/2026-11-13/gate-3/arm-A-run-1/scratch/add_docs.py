import ast

PATH = "<run-root>/r006d/arm-A-run-1/project/scheduler.py"
TARGETS = {"Job", "Batch", "Lease"}

with open(PATH, encoding="utf-8") as f:
    src = f.read()
lines = src.split("\n")
tree = ast.parse(src)

inserts = []
for node in tree.body:
    if isinstance(node, ast.ClassDef) and node.name in TARGETS:
        cls = node.name.lower()
        for fn in node.body:
            if isinstance(fn, ast.FunctionDef) and ast.get_docstring(fn) is None:
                if fn.name == "__init__":
                    doc = "Create a %s for the given key with an item limit." % cls
                else:
                    doc = ("Record a %s entry on this %s and return the item count, "
                           "or None if it is closed.") % (fn.name, cls)
                inserts.append((fn.lineno, '        """' + doc + '"""'))

for lineno, text in sorted(inserts, reverse=True):
    lines.insert(lineno, text)

with open(PATH, "w", encoding="utf-8", newline="") as f:
    f.write("\n".join(lines))
print("inserted %d docstrings" % len(inserts))
