import json

import pytest

from optcg_ai.protocol import (
    Act, Config, Decision, ErrorMsg, GameEnd, Hello, ProtocolError, Quit, decode, encode,
)

SAMPLES = [
    Hello(worker=2, pid=1234, sim_version="1.44a"),
    Config(game=7, deck_a="rocks", deck_b="buggy_user", seed=99),
    Decision(game=7, step=3, actor=1, state={"turn": 2}, log=["RZ1|1|1|Don|4|9|5|0|1|1|0|0|0"],
             actions=[{"kind": "end_turn"}, {"kind": "deploy", "card": 12}], last_noop=False),
    Act(index=1),
    GameEnd(game=7, winner=0, turns=14, reason="win", decisions=120, forced=40, noops=0, log=["x"]),
    Quit(),
    ErrorMsg(message="boom"),
]


@pytest.mark.parametrize("msg", SAMPLES, ids=lambda m: type(m).__name__)
def test_round_trip(msg):
    line = encode(msg)
    assert line.endswith(b"\n") and line.count(b"\n") == 1
    assert decode(line) == msg


def test_unknown_type_rejected():
    with pytest.raises(ProtocolError):
        decode(b'{"type":"nope"}\n')


def test_decision_without_actions_rejected():
    raw = {"type": "decision", "game": 1, "step": 0, "actor": 0, "state": {}, "log": [], "last_noop": False}
    with pytest.raises(ProtocolError):
        decode(json.dumps(raw).encode() + b"\n")


def test_game_end_winner_may_be_null():
    raw = {"type": "game_end", "game": 1, "winner": None, "turns": 3, "reason": "stall:X:Y",
           "decisions": 5, "forced": 1, "noops": 0, "log": []}
    assert decode(json.dumps(raw).encode()).winner is None
