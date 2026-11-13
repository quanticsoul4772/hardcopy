import ast

PATH = r"<run-root>\r006b\arm-A-run-1\project\scheduler.py"

with open(PATH, encoding="utf-8", newline="") as f:
    text = f.read()
eol = "\r\n" if "\r\n" in text else "\n"
lines = text.split(eol)

# Line numbers of def lines (1-based) -> op name; None means __init__.
targets = {
    "Job": {6: None, 12: "close", 19: "open", 26: "advance", 33: "renew",
            40: "drain", 47: "weigh", 54: "stamp", 61: "split"},
    "Batch": {72: None, 78: "drain", 85: "release", 92: "open", 99: "advance",
              106: "merge", 113: "seal", 120: "renew", 127: "claim"},
    "Lease": {138: None, 144: "split", 151: "merge", 158: "release", 165: "stamp",
              172: "renew", 179: "advance", 186: "weigh", 193: "rewind"},
}

inserts = []
for cls, mapping in targets.items():
    for n, op in mapping.items():
        assert lines[n - 1].lstrip().startswith("def "), (cls, n, lines[n - 1])
        if op is None:
            doc = "Create a %s with a key and an item limit (default 10)." % cls.lower()
        else:
            doc = ("Record a '%s' event if this %s is open and below its limit; "
                   "return the item count." % (op, cls.lower()))
        inserts.append((n, " " * 8 + '"""' + doc + '"""'))

for n, doc in sorted(inserts, reverse=True):
    lines.insert(n, doc)

out = eol.join(lines)
ast.parse(out)
with open(PATH, "w", encoding="utf-8", newline="") as f:
    f.write(out)
print("inserted", len(inserts), "docstrings; eol =", repr(eol))
