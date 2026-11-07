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


@dataclass
class Config:
    game: int
    deck_a: str
    deck_b: str
    seed: int


@dataclass
class Decision:
    game: int
    step: int
    actor: int
    state: dict[str, Any]
    log: list[str]
    actions: list[dict[str, Any]]
    last_noop: bool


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


@dataclass
class Quit:
    pass


@dataclass
class ErrorMsg:
    message: str


Message = Hello | Config | Decision | Act | GameEnd | Quit | ErrorMsg

_TYPES: dict[str, type] = {
    "hello": Hello, "config": Config, "decision": Decision, "act": Act,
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
