import json

import pytest

from optcg_ai.protocol import (
    Act, Config, Decision, ErrorMsg, GameEnd, Hello, HumanMove, ProtocolError, Quit, decode, encode,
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


def test_human_move_round_trips():
    m = HumanMove(game=3, step=9, actor=0, state={"turn": 2}, log=["x"], actions=[{"kind": "end_turn"}], chosen=0)
    assert decode(encode(m)) == m


def test_config_carries_human_seat_and_first():
    c = Config(game=1, deck_a="buggy_user", deck_b="rocks", seed=5, human_seat=0, first=1)
    assert decode(encode(c)) == c
    assert decode(encode(Config(game=1, deck_a="a", deck_b="b", seed=5))).human_seat is None


def test_decision_forced_defaults_false():
    raw = {"type": "decision", "game": 1, "step": 0, "actor": 0, "state": {}, "log": [], "actions": [{"kind": "end_turn"}],
           "last_noop": False}
    assert decode(json.dumps(raw).encode()).forced is False
    assert decode(json.dumps({**raw, "forced": True}).encode()).forced is True


def test_game_end_decodes_with_and_without_think_frames():
    raw = {"type": "game_end", "game": 1, "winner": 0, "turns": 3, "reason": "win", "decisions": 1, "forced": 0,
           "noops": 0, "log": []}
    assert decode(json.dumps(raw).encode() + b"\n").think_frames == 0
    assert decode(json.dumps({**raw, "think_frames": 77}).encode() + b"\n").think_frames == 77


def test_hello_decodes_with_and_without_human_seat():
    base = {"type": "hello", "worker": 1, "pid": 5, "sim_version": "1.45b"}
    assert decode(json.dumps(base).encode() + b"\n").human_seat is None
    assert decode(json.dumps({**base, "human_seat": None}).encode() + b"\n").human_seat is None
    assert decode(json.dumps({**base, "human_seat": 0}).encode() + b"\n").human_seat == 0
