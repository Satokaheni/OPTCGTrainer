import glob
import gzip
import json
import os

import pytest

import optcg_engine

ENGINE = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", ".."))
DECKS = os.path.join(ENGINE, "..", "decks")
RECORDINGS = os.path.join(ENGINE, "recordings-1.45b")
RUNS = os.path.join(ENGINE, "..", "runs")
DATA = os.path.join(ENGINE, "..", "data")


def read_deck(name):
    with open(os.path.join(DECKS, name + ".txt")) as f:
        return f.read()


def recordings():
    for path in sorted(glob.glob(os.path.join(RECORDINGS, "*.json.gz")),
                       key=lambda p: int(os.path.basename(p).split(".")[0])):
        with gzip.open(path, "rt") as f:
            yield json.load(f)


def recording(game):
    """One 1.45b recording, by its game number."""
    with gzip.open(os.path.join(RECORDINGS, f"{game}.json.gz"), "rt") as f:
        return json.load(f)


def is_plain_main(state):
    return (state["phase"] == "PlayerTurn_Action" and state["effect"] is None
            and not state["shown"] and not state["action_choices"])


def saved_games():
    """The distinct games saved in runs/*/human_games, by game id: the first file with an id wins."""
    games = {}
    for path in sorted(glob.glob(os.path.join(RUNS, "*", "human_games", "*.json"))):
        with open(path) as f:
            game = json.load(f)
        games.setdefault(game["game"], game)
    return [games[k] for k in sorted(games)]


@pytest.fixture(scope="session")
def db():
    return optcg_engine.CardDb.load()


@pytest.fixture(scope="session")
def data_dir():
    return os.path.abspath(DATA)


@pytest.fixture(scope="session")
def deck_text():
    return read_deck


@pytest.fixture(scope="session")
def recorded():
    """A main-phase table from a 1.45b recording, its decks' texts and who went first."""
    for rec in recordings():
        for move in rec["moves"]:
            state = move["state"]
            if is_plain_main(state) and state["turn"] >= 6:
                names = [rec["decks"]["0"], rec["decks"]["1"]]
                return {
                    "table": state,
                    "decks": [read_deck(n) for n in names],
                    "first": rec["first"],
                }
    raise AssertionError("no main-phase table in the recordings")


@pytest.fixture(scope="session")
def mid_effect_table():
    for rec in recordings():
        for move in rec["moves"]:
            if move["state"]["effect"] is not None:
                return move["state"]
    raise AssertionError("no table with an effect resolving in the recordings")
