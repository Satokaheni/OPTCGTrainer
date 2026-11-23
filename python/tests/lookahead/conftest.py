import json

import pytest
import torch

from optcg_ai.cards import CardDB, load_deck
from optcg_ai.imitation import HumanGameRecord
from optcg_ai.model import load
from tests.conftest import REPO

CHECKPOINTS = REPO / "runs" / "rocks_v3" / "checkpoints"
GAMES = REPO / "runs" / "rocks_v3" / "human_games"


def _net(name, db):
    path = CHECKPOINTS / name
    if not path.exists():
        pytest.skip(f"checkpoint missing: {path}")
    return load(path, db.size).eval()


@pytest.fixture(scope="session")
def db():
    return CardDB.from_dump(REPO / "data" / "cards_dump.jsonl")


@pytest.fixture(scope="session")
def rocks600(db):
    return _net("rocks@600.pt", db)


@pytest.fixture(scope="session")
def buggy600(db):
    return _net("buggy_user@600.pt", db)


@pytest.fixture(scope="session")
def record():
    files = sorted(GAMES.glob("*.json"))
    if not files:
        pytest.skip(f"no saved games in {GAMES}")
    return HumanGameRecord.from_json(json.loads(files[0].read_text()))


@pytest.fixture(scope="session")
def decks(record):
    return {seat: load_deck(REPO / "decks" / f"{name}.txt") for seat, name in record.decks.items()}
