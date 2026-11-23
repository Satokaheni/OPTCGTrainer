import json, sys
from collections import Counter
from optcg_ai.reveals import RevealTracker
leak = total = 0; game=None
for line in open(sys.argv[1]):
    r = json.loads(line)
    if r["game"] != game:
        game, t = r["game"], RevealTracker(trust_visibility_flags=True)
    t.feed(r["lines"]); total += 1
    for s in (0,1):
        real = Counter(c["id"] for c in r["a"]["players"][s]["hand"])
        if (t.known_in_hand(s) - Counter(r["known"][s])) & real: leak += 1; break
print(f"trust_visibility_flags=True on engine logs: {leak} of {total} decisions leak a hidden hand card")
