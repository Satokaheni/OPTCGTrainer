"""A card with effect data that no recorded sim game has replayed is refused as "not tested against the
sim yet", though every setting it uses runs. The test set is made up here and has no tested list of its
own, so the live list can't change what it says."""
import json

import pytest

import optcg_engine

NOT_TESTED = "not tested against the sim yet"


def line(card_id, definition):
    return f"{card_id}\t{json.dumps({'cardDefinition': definition})}\n"


@pytest.fixture
def made_up_set(tmp_path):
    """A leader, thirteen plain Characters, and one Character whose [On Play] draws a card."""
    leader = {"cardType": 0, "characterName": "Leader", "cardLife": 5, "cardPower": 5000}
    plain = lambda n: {"cardType": 1, "characterName": f"Plain {n}", "cardCost": 1, "cardPower": 3000}
    draws = {
        "cardType": 1, "characterName": "Draws", "cardCost": 1, "cardPower": 3000,
        "actionV3s": [{"proc": {"OnPlay": True}, "steps": [{"details": {}, "target": [], "effect": {"DrawCards": 1}}]}],
    }
    dump = line("T-L1", leader) + "".join(line(f"T-C{n}", plain(n)) for n in range(1, 14)) + line("T-X1", draws)
    (tmp_path / "cards_dump.jsonl").write_text(dump)
    (tmp_path / "card_text.jsonl").write_text("")
    return optcg_engine.CardDb.load(str(tmp_path))


def deck(last):
    """Fifty cards: four of each of twelve plain Characters, and `last`."""
    return "1xT-L1\n" + "".join(f"4xT-C{n}\n" for n in range(1, 13)) + last


def test_a_card_whose_effect_no_game_has_replayed_is_refused(made_up_set):
    with pytest.raises(optcg_engine.DeckRefused, match=NOT_TESTED) as refused:
        optcg_engine.FullGame.new(made_up_set, deck("2xT-X1\n"), deck("2xT-C13\n"), 0, 1)
    assert refused.value.cards == {"T-X1": [NOT_TESTED]}


def test_the_same_decks_without_it_are_played(made_up_set):
    game = optcg_engine.FullGame.new(made_up_set, deck("2xT-C13\n"), deck("2xT-C13\n"), 0, 1)
    assert game.full_decision() is not None
