"""Final-review probe: reads probe_hidden.rs's dump, feeds the engine's log lines to the real
RevealTracker, and compares the real build_view of world A and world B for each seat."""
import json
import sys
from collections import Counter
from dataclasses import asdict
from pathlib import Path

from optcg_ai.cards import load_deck
from optcg_ai.infofilter import build_view
from optcg_ai.reveals import RevealTracker

root = Path(sys.argv[2])
decks = {0: load_deck(root / "decks/rocks.txt"), 1: load_deck(root / "decks/buggy_user.txt")}
tally = Counter()
examples = []
tracker, game = None, None
for line in open(sys.argv[1]):
    r = json.loads(line)
    if r["game"] != game:
        game, tracker = r["game"], RevealTracker()
    tracker.feed(r["lines"])
    tally["decisions"] += 1
    for s in (0, 1):
        claimed = tracker.known_in_hand(s)
        engine = Counter(r["known"][s])
        real = Counter(c["id"] for c in r["a"]["players"][s]["hand"])
        over = claimed - engine
        if over:
            tally["tracker claims a hand card the engine hides"] += 1
            if over & real:
                tally["... and it really is there, so build_view shows it (LEAK)"] += 1
                if len(examples) < 8:
                    examples.append(("leak", r["game"], r["step"], s, dict(over & real)))
        under = engine - claimed
        if under:
            tally["engine knows a hand card the tracker misses"] += 1
    for w in r["worlds"]:
        s = w["seat"]
        va, vb = asdict(build_view(r["a"], s, tracker, decks)), asdict(build_view(w["b"], s, tracker, decks))
        if va != vb:
            tally["build_view differs between A and B"] += 1
            keys = [k for k in va if va[k] != vb[k]]
            if len(examples) < 16:
                examples.append(("view", r["game"], r["step"], s, keys))
        if w["opts_a"] != w["opts_b"]:
            tally["options differ between A and B"] += 1
            if len(examples) < 24:
                examples.append(("opts", r["game"], r["step"], s, r["a"]["phase"]))
for k, v in tally.items():
    print(f"{v:>8}  {k}")
for e in examples:
    print("EXAMPLE", e)
