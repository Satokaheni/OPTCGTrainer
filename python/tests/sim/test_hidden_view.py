"""Milestone 2, risk 2: in the window, Zach (seat 0) sees only what a real game shows him.

"Hidden" here means exactly what the AI's own info filter hides from a seat: the opponent's hand (except cards
revealed in the log), both decks, face-down life, and the opponent's search results. The bridge's debug view
reports what the screen actually drew after hiding."""
import re
from collections import defaultdict

import pytest

from optcg_ai.agents import RandomPolicy
from optcg_ai.cards import load_deck
from optcg_ai.infofilter import build_view
from optcg_ai.reveals import RevealTracker
from tests.conftest import REPO
from tests.sim.conftest import run_games

CARD_ID = re.compile(r"\b(?:[A-Z]{2,4}\d{0,2}-\d{3}|P-\d{3})\b")
BLOCKED_MENU = {"RestartTurn", "BackTurn", "ForwardTurn", "SaveGameState", "ReportBug", "OPBounty", "CancelMatch", "DownloadLog"}


def walk(result):
    """Each decision with Zach's view at that moment and the log text added since the previous one."""
    decks = {m.game: {0: load_deck(REPO / "decks" / f"{m.deck_a}.txt"), 1: load_deck(REPO / "decks" / f"{m.deck_b}.txt")}
             for m in result.matchups}
    trackers = defaultdict(RevealTracker)
    for d in sorted(result.decisions, key=lambda d: (d.game, d.step)):
        trackers[d.game].feed(d.log)
        seen = build_view(d.state, 0, trackers[d.game], decks[d.game])
        lines = d.state["view"]["log_new"]
        starts = [i for i, line in enumerate(lines) if line.startswith("Version is")]
        if starts:  # the end of the previous game arrives with this game's first lines
            lines = lines[starts[-1]:]
        yield d, seen, "\n".join(lines)


def hidden_uids_for_seat0(state) -> set[int]:
    me, opp = state["players"]
    hidden = {c["uid"] for c in opp["hand"]}
    hidden |= {c["uid"] for p in (me, opp) for c in p["deck"]}
    hidden |= {c["uid"] for p in (me, opp) for c in p["life"] if not c["face_up"]}
    if state["actor"] == 1:  # Rocks's search results; trash picks are public
        public = {c["uid"] for p in (me, opp) for z in ("trash", "characters", "stage") for c in p[z]}
        hidden |= {c["uid"] for c in state["shown"]} - public
    return hidden


def where(uids, state) -> dict:
    """Which zone each uid is in, plus the phase and effect, for failure messages."""
    out = {"phase": state["phase"], "effect": state.get("effect"), "actor": state["actor"]}
    for seat, p in enumerate(state["players"]):
        for zone in ("hand", "deck", "life", "trash", "characters", "stage"):
            for c in p[zone]:
                if c["uid"] in uids:
                    out[c["uid"]] = f"seat{seat}.{zone}"
    for c in state["shown"]:
        if c["uid"] in uids:
            out[c["uid"]] = out.get(c["uid"], "") + "+shown"
    return out


def mentions_hidden_cards(new_text, state, seen) -> set[str]:
    """Card ids in the new log text that only exist in Rocks's hidden zones and that Zach doesn't know of."""
    me, opp = state["players"]
    public = {c["id"] for p in (me, opp) for z in ("characters", "stage", "trash") for c in p[z]}
    public |= {p["leader"]["id"] for p in (me, opp) if p["leader"]}
    public |= {c["id"] for p in (me, opp) for c in p["life"] if c["face_up"]}
    public |= {c["id"] for c in me["hand"]} | set(seen.opp_known_hand)
    rocks_hidden = {c["id"] for c in opp["hand"] + opp["deck"]} | {c["id"] for c in opp["life"] if not c["face_up"]}
    return {cid for cid in CARD_ID.findall(new_text) if cid in rocks_hidden and cid not in public}


@pytest.mark.sim
@pytest.mark.window
def test_zach_sees_only_what_a_real_game_shows(tmp_path):
    result = run_games(RandomPolicy, n_games=2, workers=1, windowed=True, log_dir=tmp_path,
                       extra_args=["-optcgHumanSeat", "0", "-optcgScriptedHuman", "3", "-optcgDebugView",
                                   "-optcgMaxDecisions", "1500"])
    assert len(result.ends) == 2 and result.aborts == []
    checked = 0
    for d, seen, new_text in walk(result):
        view = d.state["view"]
        hidden = hidden_uids_for_seat0(d.state)
        leaked = hidden & set(view["faces_shown"])
        assert not leaked, f"faces drawn for hidden cards at game {d.game} step {d.step}: {where(leaked, d.state)}"
        assert not hidden & set(view["preview_reveals"]), f"hover preview shows a hidden card at step {d.step}"
        assert not mentions_hidden_cards(new_text, d.state, seen), f"log names hidden cards: {new_text!r}"
        assert not {"PeekOppLife", "PeekMyLife"} & set(view["buttons"])
        assert not BLOCKED_MENU & set(view["menu"]), f"blocked menu buttons still active: {view['menu']}"
        checked += 1
    assert checked > 20
