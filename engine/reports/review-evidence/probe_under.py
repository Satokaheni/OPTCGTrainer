import json, sys
from collections import Counter
from optcg_ai.reveals import RevealTracker
first = {}
hist = {}
game=None
for line in open(sys.argv[1]):
    r = json.loads(line)
    if r["game"] != game:
        game, tracker, hist = r["game"], RevealTracker(), []
    tracker.feed(r["lines"]); hist.append(r["lines"])
    for s in (0,1):
        under = Counter(r["known"][s]) - tracker.known_in_hand(s)
        for cid in under:
            key=(game,s,cid)
            if key not in first:
                first[key]=(r["step"], [l[:140] for l in sum(hist[-3:],[]) if not l.startswith('RZ1')][-6:])
c=Counter(k[2] for k in first)
print(c.most_common(10))
for k,v in list(first.items())[:6]:
    print(k, v)
