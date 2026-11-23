"""Wire protocol between the in-sim bridge and the trainer: one JSON object per line, tagged by "type"."""
from __future__ import annotations

import dataclasses
import json
from dataclasses import dataclass, field
from typing import Any


class ProtocolError(ValueError):
    """A line that is not a valid bridge message."""


@dataclass
class Hello:
    worker: int
    pid: int
    sim_version: str
    human_seat: int | None = None  # the seat a person plays; set only by a bridge that waits without blocking


@dataclass
class Config:
    game: int
    deck_a: str
    deck_b: str
    seed: int
    human_seat: int | None = None  # a person plays this seat through the sim window; the bridge plays the other
    first: int | None = None  # the seat that goes first, when it is set rather than rolled


@dataclass
class Decision:
    game: int
    step: int
    actor: int
    state: dict[str, Any]
    log: list[str]
    actions: list[dict[str, Any]]
    last_noop: bool
    forced: bool = False  # the one legal move, sent only when the bridge runs with -optcgSendForced


@dataclass
class HumanMove:
    """A decision the person on the human seat made through the UI, with every action they could have taken."""
    game: int
    step: int
    actor: int
    state: dict[str, Any]
    log: list[str]
    actions: list[dict[str, Any]]
    chosen: int
    intended: int | None = None  # test only: what a scripted stand-in meant to do


@dataclass
class Act:
    index: int


@dataclass
class GameEnd:
    game: int
    winner: int | None
    turns: int
    reason: str
    decisions: int
    forced: int
    noops: int
    log: list[str] = field(default_factory=list)
    probe_fails: int = 0  # main-phase probes that could not restore the screen
    human_moves: int = 0  # decisions recorded for the human seat
    unattributed: int = 0  # human-seat decisions where the game moved on without a listed action
    off_list: int = 0  # human-seat button presses that matched no listed action (passed through, not recorded)
    waited_frames: int = 0  # frames the sim kept running while it waited for this game's config
    think_frames: int = 0  # frames the sim kept drawing while it waited for Rocks's answers


@dataclass
class Quit:
    pass


@dataclass
class ErrorMsg:
    message: str


Message = Hello | Config | Decision | HumanMove | Act | GameEnd | Quit | ErrorMsg

_TYPES: dict[str, type] = {
    "hello": Hello, "config": Config, "decision": Decision, "human_move": HumanMove, "act": Act,
    "game_end": GameEnd, "quit": Quit, "error": ErrorMsg,
}
_NAMES = {cls: name for name, cls in _TYPES.items()}


def encode(msg: Message) -> bytes:
    """Serialize one message as a newline-terminated JSON line."""
    payload = {"type": _NAMES[type(msg)], **dataclasses.asdict(msg)}
    return json.dumps(payload, separators=(",", ":")).encode() + b"\n"


def decode(line: bytes) -> Message:
    """Parse one JSON line into its message dataclass; raises ProtocolError on anything malformed."""
    try:
        raw = json.loads(line)
    except json.JSONDecodeError as exc:
        raise ProtocolError(f"not JSON: {line[:200]!r}") from exc
    if not isinstance(raw, dict):
        raise ProtocolError("message is not an object")
    cls = _TYPES.get(raw.pop("type", None))
    if cls is None:
        raise ProtocolError(f"unknown message type in {line[:200]!r}")
    names = {f.name for f in dataclasses.fields(cls)}
    required = {f.name for f in dataclasses.fields(cls)
                if f.default is dataclasses.MISSING and f.default_factory is dataclasses.MISSING}
    missing = required - raw.keys()
    if missing:
        raise ProtocolError(f"{cls.__name__} missing fields {sorted(missing)}")
    return cls(**{k: v for k, v in raw.items() if k in names})
