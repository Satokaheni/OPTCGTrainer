"""The AI orders its own put-backs (Mr.3, Cross Guild, Streusen), and the deck takes that order.

At a put-back the bridge offers Finalize plus one pick per unplaced card (PutBack.cs). A pick moves that card to just
after the placed ones; Finalize puts the cards back with shown[0] reached first. The sim's move records after Finalize
must match: to the bottom, the cards move in shown order; to the top, in reverse (the last moved ends on top)."""
from collections import defaultdict

import pytest

from optcg_ai.agents import RandomPolicy
from tests.sim.conftest import run_games


def _deck_to_deck(log, owner):
    out = []
    for line in log:
        f = line.split("|")
        if not (line.startswith("RZ1|") and f[1].isdigit() and len(f) >= 8 and f[2] == str(owner)):
            continue
        if f[4] != "0" or f[6] != "0":
            break
        out.append(f[3])
    return out


@pytest.mark.sim
def test_the_ai_picks_its_put_back_order_and_the_deck_takes_it():
    result = run_games(RandomPolicy, n_games=16, workers=4, extra_args=["-optcgSendForced"], timeout=900)
    assert result.aborts == []
    games = defaultdict(list)
    for d in result.decisions:
        games[d.game].append(d)
    picks = finals = to_top = 0
    for ds in games.values():
        ds.sort(key=lambda d: d.step)
        for d, nxt in zip(ds, ds[1:]):
            st = d.state
            if "placed" not in st:
                continue
            k, shown = st["placed"], st["shown"]
            unplaced = [c["uid"] for c in shown[k:]]
            assert d.actions[0].get("button") == "FinalizeTopDeck"
            assert [a["card"] for a in d.actions[1:]] == (unplaced if len(unplaced) >= 2 else [])
            if "placed" in nxt.state and nxt.state.get("effect") == st.get("effect") and nxt.state["placed"] == k + 1:
                picks += 1
                after = [c["uid"] for c in nxt.state["shown"]]
                assert after[:k] == [c["uid"] for c in shown[:k]] and after[k] in unplaced
                assert sorted(after) == sorted(c["uid"] for c in shown)
                continue
            finals += 1
            to_top += bool(st["to_top"])
            order = [c["id"] for c in shown]
            assert _deck_to_deck(nxt.log, d.actor + 1) == (order[::-1] if st["to_top"] else order)
    print(f"\nput-back picks {picks}, finalizes {finals}, of them to the top {to_top}")
    assert picks > 0 and finals > 0
