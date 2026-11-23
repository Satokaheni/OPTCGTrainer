# Card Text, Battle Marks and Learning Rework Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give the AI each card's official text and marks for which cards are in the battle. Make Zach's games train the AIs without damaging them. Prepare a fresh run `rocks_v2`, and produce the report he reads before it trains for real.

**Architecture:** The official card list is fetched once to `data/card_text.jsonl`.
- **Text reader:** each card's text becomes a fixed table of word ids and values per card index, stored as buffers inside the network. A small reader turns each distinct card's text into a vector that is added to its tokens.
- **Battle marks:** four extra columns in each token's features. The bridge also sends the pending effect's targets.
- **Learning from his games:**
  - Play sessions stop changing Rocks and Buggy. They save Rocks's probabilities and values so later PPO updates can reuse those games for 10 updates.
  - Buggy's copying lives only inside PPO, at weight 0.1 and about one pass over his decisions per update, behind a tripwire.
  - The you bot is rebuilt from Buggy after each session and only plays in Rocks's training once admitted.
- **Training report:** a new command plays the new run against `rocks_v1` and counts the misplays.

**Tech Stack:** Python 3 (torch, numpy; no new dependencies; HTML is parsed with the standard library), C# bridge patched into the Unity Mono sim, pytest (with `-m sim` for real-sim tests).

**Spec:** `docs/superpowers/specs/2026-11-07-card-text-and-learning-rework-design.md`

## Global Constraints

- **No git:** don't commit and don't ask about merging. There are no commit steps in this plan.
- **Read-only:** never write to `~/Downloads/1.44a_Mac`, `~/Downloads/1.45a_Mac` or `~/Library/Application Support/com.Batsu.OPTCGSim`.
- **Hidden info:** the AI never sees his hand, deck order or face-down life, including in training data. An unknown card in the opponent's hand must stay textless.
- **Network:** the only traffic is reading the official card list, `https://en.onepiece-cardgame.com/cardlist/`, at about one request per second.
- **The Mac:** training runs on Zach's Mac, and disk stays bounded.
- **Halt loop:** halt, fix test-first, restore the last clean checkpoint, relaunch in the background. A restart needs a code change.
- **Report before training:** report to Zach before any overnight self-play. This plan builds and smoke-tests `rocks_v2` but does **not** start its real run.
- **`rocks_v1`:** its checkpoints stay loadable and playable with the inputs they were trained on.
- Rerun `scripts/make_sim_copy.sh` after any change under `bridge/`.
- **Commands:** unit tests run with `cd python && uv run pytest`, sim tests with `cd python && uv run pytest -m sim`.

## Review Focus

1. **Hidden info through text.** A card whose number the seat can't know must get no text. Scrambling the opponent's hidden cards must leave a text-reading network's outputs unchanged. Pinned in Task 6: `test_hidden_cards_get_no_text_and_change_nothing`.
2. **Cards with no official text.** A card in the sim's database that the site lacks, an `_p1`-style reprint, or a vanilla card with no effect must encode without error. The first gets no text, the second its base card's text, the third an explicit "no effect" word. Pinned in Task 2: `test_missing_and_reprint_and_vanilla_cards`.
3. **`rocks_v1` checkpoints still play the same.** An old checkpoint (config without `inputs`) must load and give exactly the logits it gave before the encoder grew to 12 feature columns. Pinned in Task 6: `test_v1_checkpoint_gives_the_same_logits`.
4. **Resuming `rocks_v2`.** After `--resume`, the text buffers and the tripwire's best-sureness value carry over. A restart must not reset the 10-point baseline. Pinned in Task 9: `test_tripwire_baseline_survives_resume`.
5. **A session that ends with no finished game.** Ctrl-C or two broken games must leave the you bot and its admission file untouched. Pinned in Task 10: `test_session_with_no_finished_games_leaves_the_you_bot_alone`.

---

### Task 1: Fetch the official card text

**Files:**
- Create: `python/optcg_ai/cardtext_fetch.py`, `scripts/fetch_card_text.sh`
- Create: `python/tests/fixtures/cardlist/` (two saved search-result pages, fetched once while doing this task: `?freewords=EB05-021` and `?freewords=ST25-003`, plus `?freewords=OP09-057` for a trigger)
- Test: `python/tests/test_cardtext_fetch.py`
- Output: `data/card_text.jsonl`

**Interfaces:**
- Produces: `parse_cardlist(html: str) -> list[dict]`. Each dict has keys `id`, `name`, `category`, `types` (list[str]), `attribute` (list[str]), `effect` (str) and `trigger` (str).
- Produces: `fetch_all(out: Path, card_ids: set[str], delay: float = 1.0) -> dict[str, int]`, which returns `{"cards": n, "missing": m}` and writes the JSONL atomically. All network reads go through `_get(url: str) -> str`, so tests can replace it.
- Produces: `data/card_text.jsonl`, one JSON object per line with the keys above and sorted by `id`.

Page structure, checked in a browser on 2026-11-07:
- **Cards:** each card is a `dl.modalCol` whose `id` is the card number. Reprints use ids like `EB05-021_p1`.
- **Name:** `.cardName`.
- **Effect:** `.text`, with an `Effect` label prefix.
- **Trigger:** `.trigger`, with a `Trigger` label prefix, present only on some cards.
- **Types:** `.feature`, with a `Type` prefix, split on `/`. For example `TypeCross Guild/Former Baroque Works`.
- **Attribute:** `.attribute`, with an `Attribute` prefix, split on `/`.
- **Number, rarity and category:** `.infoCol`, as `ST25-003 | SR | CHARACTER`.
- **Sets:** the page has `select#series` with 63 options. Each set's full list is `?series=<value>`; the empty values are "Recording" and "ALL".

- [ ] **Step 1: Save the fixture pages** with one plain GET each into `python/tests/fixtures/cardlist/`.
- [ ] **Step 2: Write the failing tests**

```python
def test_parse_reads_alvidas_effect_exactly():
    cards = {c["id"]: c for c in parse_cardlist(FIX("EB05-021"))}
    a = cards["EB05-021"]
    assert a["name"] == "Alvida" and a["types"] == ["Cross Guild"] and a["trigger"] == ""
    assert a["effect"].startswith("[On Play] Draw 2 cards and play up to 1 {Cross Guild} type Character card "
                                  "with a cost of 8 or less from your hand.")
    assert "[When Attacking] Negate the effect of up to 1 of your opponent's Characters" in a["effect"]

def test_parse_splits_types_and_keeps_triggers():
    cards = {c["id"]: c for c in parse_cardlist(FIX("ST25-003")) + parse_cardlist(FIX("OP09-057"))}
    assert cards["ST25-003"]["types"] == ["Cross Guild", "Former Baroque Works"]
    assert cards["OP09-057"]["trigger"] == "[Trigger] Activate this card's [Main] effect."

def test_reprints_fold_into_the_base_card(tmp_path, monkeypatch):
    # the EB05-021 page lists EB05-021 and EB05-021_p1 with the same text, and carries the series <select>
    monkeypatch.setattr(cardtext_fetch, "_get", lambda url: FIX("EB05-021"))
    fetch_all(tmp_path / "t.jsonl", {"EB05-021"}, delay=0)
    lines = [json.loads(l) for l in (tmp_path / "t.jsonl").read_text().splitlines()]
    assert [c["id"] for c in lines] == ["EB05-021"]

def test_a_failed_fetch_leaves_no_partial_file(tmp_path, monkeypatch):
    calls = iter(range(100))
    def flaky(url):
        if next(calls) == 3: raise OSError("network down")
        return FIX("EB05-021")
    monkeypatch.setattr(cardtext_fetch, "_get", flaky)
    with pytest.raises(OSError): fetch_all(tmp_path / "t.jsonl", {"EB05-021"}, delay=0)
    assert not (tmp_path / "t.jsonl").exists()
```

- [ ] **Step 3: Run them:** `cd python && uv run pytest tests/test_cardtext_fetch.py -v`. Expected: FAIL (module missing).
- [ ] **Step 4: Implement** with `urllib.request` and `html.parser`. Use a generic client User-Agent, never the user's email.
  - `fetch_all` reads the series list from the first page, fetches each series with `delay` between requests, and merges the results.
  - Ids with a `_p` suffix go to their base id; the first text seen wins.
  - It prints the ids in `card_ids` that the site lacks, then writes the file atomically (tmp file, then `os.replace`).
  - `scripts/fetch_card_text.sh` runs it with `card_ids` = every id in `data/cards_dump.jsonl`.
- [ ] **Step 5: Run the tests.** Expected: PASS.
- [ ] **Step 6: Fetch for real:** `scripts/fetch_card_text.sh`. Expected: about 63 requests, about 1-2 minutes, and a `missing` count printed. All 30 deck cards must be present. Check with `python3 -c` over `decks/buggy_user.txt` and `decks/rocks.txt`, which prints `0 deck cards missing`.

### Task 2: Words, vocabulary and the per-card text table

**Files:**
- Create: `python/optcg_ai/cardtext.py`
- Test: `python/tests/test_cardtext.py`

**Interfaces:**
- Consumes: `data/card_text.jsonl` (Task 1); `CardDB.index(card_id)` and `CardDB.size` (existing).
- Produces:
  - `@dataclass CardText(id: str, name: str, types: list[str], effect: str, trigger: str)`
  - `load_card_text(path: Path) -> dict[str, CardText]`
  - `SEG_NAME, SEG_TYPES, SEG_EFFECT, SEG_TRIGGER = 0, 1, 2, 3`
  - `tokenize(ct: CardText, names: set[str]) -> list[tuple[str, float, int]]`, giving (word, value, segment) triples
  - `class Vocab` with `build(texts: dict[str, CardText]) -> Vocab`, `id(word) -> int`, `__len__`. `<pad>` is 0 and `<unk>` is 1.
  - `@dataclass TextTable(words: Tensor[long, N+1, L], values: Tensor[float, N+1, L], segments: Tensor[long, N+1, L])` with `TextTable.build(db: CardDB, texts, vocab, max_len: int = 256) -> TextTable`. Row `i` is the card with `CardDB` index `i`. Row 0, the unknown card, is all `<pad>`.
  - `load_text_table(db: CardDB, path: Path = REPO / "data" / "card_text.jsonl") -> TextTable`

**Word rules**, from the spec and Zach's notes:
- The name segment is `name:<lower name>`.
- The types segment is one `type:<lower type>` per type.
- The effect and trigger segments are lower-cased words and punctuation.
- **Bracketed text:** if it matches a card name in `names` (case-insensitive), it becomes `name:<lower name>`. Otherwise it is a single timing word such as `[on play]`, `[when attacking]` or `[activate: main]`.
- **Braces:** `{X}` becomes `type:<lower X>`.
- **Numbers:** a number becomes the word `<num>` with its value: `n/10000` when `n >= 1000`, otherwise `n/10`.
- **Signs:** a leading `+`, `-` or `−` before a number becomes its own word `+` or `-`.
- **Empty parts:** an empty effect is the single word `<no effect>`, and an empty trigger is `<no trigger>`.
- **Values:** every word that isn't a number has value 0.
- **Overflow:** a card longer than `max_len` is truncated, and the truncated ids are logged once.

- [ ] **Step 1: Write the failing tests**

```python
ALV = CardText("EB05-021", "Alvida", ["Cross Guild"], "[On Play] Draw 2 cards and play up to 1 {Cross Guild} type Character card with a cost of 8 or less from your hand. Then, you cannot play Character cards during this turn.[When Attacking] Negate the effect of up to 1 of your opponent's Characters during this turn.", "")

def test_timing_tags_are_single_words():
    words = [w for w, _, _ in tokenize(ALV, NAMES)]
    assert "[on play]" in words and "[when attacking]" in words

def test_numbers_keep_exact_values():
    toks = tokenize(ALV, NAMES)
    assert ("<num>", pytest.approx(0.8), SEG_EFFECT) in toks   # "cost of 8 or less"
    assert ("<num>", pytest.approx(0.2), SEG_EFFECT) in toks   # "Draw 2"
    newgate = TEXTS["OP17-040"]
    assert ("<num>", pytest.approx(0.3), SEG_EFFECT) in tokenize(newgate, NAMES)  # "+3000"

def test_types_in_text_match_card_types():
    alv = {w for w, _, s in tokenize(ALV, NAMES) if s == SEG_EFFECT}
    croc = {w for w, _, s in tokenize(TEXTS["ST25-003"], NAMES) if s == SEG_TYPES}
    assert "type:cross guild" in alv and "type:cross guild" in croc

def test_card_names_in_text_match_card_names():
    alvida_st = {w for w, _, s in tokenize(TEXTS["ST25-001"], NAMES) if s == SEG_EFFECT}  # "your Leader is [Buggy]"
    buggy = {w for w, _, s in tokenize(TEXTS["OP09-042"], NAMES) if s == SEG_NAME}
    assert "name:buggy" in alvida_st and "name:buggy" in buggy

def test_missing_and_reprint_and_vanilla_cards():
    table = TextTable.build(DB, TEXTS, VOCAB)
    assert (table.words[0] == 0).all()                       # unknown card: no text
    assert (table.words[DB.index(MISSING_ID)] == 0).all()     # a sim card the site lacks (pick one from Task 1's missing list)
    vanilla = next(t for t in TEXTS.values() if t.effect == "")
    assert VOCAB.id("<no effect>") in table.words[DB.index(vanilla.id)].tolist()
```

- [ ] **Step 2: Run them:** `cd python && uv run pytest tests/test_cardtext.py -v`. Expected: FAIL (module missing).
- [ ] **Step 3: Implement `cardtext.py`.** `names` is the set of every `CardText.name`.
- [ ] **Step 4: Run the tests.** Expected: PASS. Also print `len(VOCAB)` and `L` for the ledger.

### Task 3: Cross-check the text against the sim's effect data

**Files:**
- Create: `python/optcg_ai/textcheck.py`
- Test: `python/tests/test_textcheck.py`

**Interfaces:**
- Consumes: `CardText` (Task 2) and the sim's raw card definitions (`json.loads(payload)["cardDefinition"]` from `data/cards_dump.jsonl`).
- Produces: `cross_check(ct: CardText, defn: dict) -> list[str]`, human-readable mismatches where an empty list means it matches. Also `check_decks(deck_paths: list[Path]) -> dict[str, list[str]]`, one entry per distinct card in those decks.

**What it compares:**
- **Timing tags.** These text tags must match the sim's flags (`proc` in `actionV3s`, triggers in `cardActions`): `[On Play]` (OnPlay), `[When Attacking]` (OnAttack), `[Activate: Main]` (ActivateMain), `[Counter]` on an Event (Counter), `[Trigger]` (Trigger), `[On K.O.]` (OnKO), `[Once Per Turn]` (OncePerTurn), `[On Your Opponent's Attack]` (OnOpponentAttack), and `[Blocker]` and `[Rush]` (the effect keys Blocker and Rush).
- **Draws.** "Draw N card(s)" must match `DrawCards == N` somewhere in that card's steps.
- **Cost limits.** "cost of N or less" must match some `CostOrLess == N`.

- [ ] **Step 1: Write the failing tests**

```python
def test_alvida_matches_the_sim():
    assert cross_check(TEXTS["EB05-021"], DEFS["EB05-021"]) == []

def test_a_draw_mismatch_is_reported():
    d = copy.deepcopy(DEFS["EB05-021"]); d["actionV3s"][0]["steps"][0]["effect"]["DrawCards"] = 3
    assert cross_check(TEXTS["EB05-021"], d) == ["draw: text says 2, sim says 3"]

def test_a_missing_timing_tag_is_reported():
    d = copy.deepcopy(DEFS["EB05-021"]); d["actionV3s"][1]["proc"]["OnAttack"] = False
    assert "[when attacking]: in the text, not in the sim" in cross_check(TEXTS["EB05-021"], d)
```

- [ ] **Step 2: Run them:** `cd python && uv run pytest tests/test_textcheck.py -v`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: PASS. Then run `check_decks` on both decks and record the mismatch list in the ledger. It goes into Task 12's report and isn't a test.

### Task 4: The bridge sends the pending effect's targets

**Files:**
- Modify: `bridge/StateWriter.cs` (`Effect()`, around lines 104-115)
- Modify: `python/optcg_ai/infofilter.py` (`SeatView`, `build_view`)
- Test: `python/tests/test_infofilter.py`, `python/tests/sim/test_effect_targets.py` (new)

**Interfaces:**
- Produces: `state["effect"]` is `{"card": uid|null, "step": int, "targets": [uid, ...]}`. The targets are `aca.goMainTarget`, `aca.lgoTargets` and `aca.goSaveTarget` (fields of `ActivatedCardAction`, decompiled at `~/Work/optcg-recon/decompiled/ActivatedCardAction.cs:62,64,86`), non-null and distinct, in that order. `goSaveTarget` is the card Kyo-style "instead" effects would save.
- Produces: `SeatView.effect_source: CardView | None` and `SeatView.effect_targets: list[CardView]`. Both are looked up in the seat's own `index`, so uids the seat can't see are dropped. A missing `targets` key, as in old records, means `[]`.

- [ ] **Step 1: Write the failing tests**

```python
# test_infofilter.py
def test_effect_targets_only_include_cards_the_seat_can_see():
    st = fixture_with_effect(card=VISIBLE_UID, targets=[VISIBLE_CHAR_UID, OPP_HIDDEN_HAND_UID])
    v = build_view(st, seat, RevealTracker(), decks)
    assert v.effect_source.uid == VISIBLE_UID
    assert [c.uid for c in v.effect_targets] == [VISIBLE_CHAR_UID]

def test_old_states_without_targets_still_build():
    st = fixture_with_effect(card=VISIBLE_UID); st["effect"].pop("targets", None)
    assert build_view(st, seat, RevealTracker(), decks).effect_targets == []

# tests/sim/test_effect_targets.py
@pytest.mark.sim
def test_effects_report_their_targets():
    result = run_games(RandomPolicy, n_games=8, workers=2, timeout=400)
    effects = [d.state["effect"] for d in result.decisions if d.state["effect"]]
    assert effects and all("targets" in e for e in effects)
    assert any(e["targets"] for e in effects), "some effect had a target"
```

- [ ] **Step 2: Run them:** `cd python && uv run pytest tests/test_infofilter.py -v`. Expected: the two new tests FAIL.
- [ ] **Step 3: Implement** the C# change and the `infofilter` change. Rebuild with `scripts/make_sim_copy.sh`. Expected: its `check` step passes.
- [ ] **Step 4: Run the tests:** `uv run pytest tests/test_infofilter.py -v` passes, then `uv run pytest -m sim tests/sim/test_effect_targets.py -v` passes. If no effect ever has a target in 8 random games, raise to 24 games before concluding that the engine doesn't fill the fields. If it truly doesn't, ledger a ruling: ship the attacking, being-attacked and source marks without the target mark, and tell Zach.

### Task 5: Battle marks on the card tokens

**Files:**
- Modify: `python/optcg_ai/encode.py` (`F_TOK`, `_Tokens.card_view`, `encode`)
- Test: `python/tests/test_encode.py`

**Interfaces:**
- Consumes: `SeatView.attacker`, `.defender` (existing), `.effect_source` and `.effect_targets` (Task 4).
- Produces: `F_TOK = 12`. Columns 0-7 are exactly as before. The new columns are 8 attacking, 9 being attacked, 10 the source of the effect being resolved, and 11 a target of the effect being resolved. Each is 1.0 or 0.0 per `card_view` token. Counted tokens such as pools and trash get 0. Also `F_TOK_V1 = 8`, and `encode_with_index(view, actions, db) -> tuple[Encoded, dict[int, int]]` (Encoded plus a uid → token-index map; `encode` returns its first element) for tests and the report.

- [ ] **Step 1: Write the failing tests**

```python
def test_attacker_and_defender_are_marked_on_their_cards():
    fx = fixture_where_a_character_is_attacked()     # first fixture in fixtures/decisions whose defender isn't a leader
    view = view_of(fx); enc, tok = encode_with_index(view, fx["actions"], DB)
    feat = enc.tok_feat
    assert feat[tok[view.attacker.uid]][8] == 1 and feat[tok[view.defender.uid]][9] == 1
    assert feat[tok[view.me.leader.uid]][9] == 0 and feat[tok[view.opp.leader.uid]][9] == 0  # Linlin case
    assert feat[:, 8].sum() == 1 and feat[:, 9].sum() == 1

def test_effect_source_and_targets_are_marked():
    fx = load(FIXTURES[0]); st = fx["state"]
    src, tgt = [c["uid"] for c in st["players"][st["actor"]]["characters"] + [st["players"][st["actor"]]["leader"]]][:2]
    st["effect"] = {"card": src, "step": 0, "targets": [tgt]}
    view = view_of(fx, state=st); enc, tok = encode_with_index(view, fx["actions"], DB)
    assert enc.tok_feat[tok[src]][10] == 1 and enc.tok_feat[tok[tgt]][11] == 1
    assert enc.tok_feat[:, 10].sum() == 1 and enc.tok_feat[:, 11].sum() == 1

def test_first_eight_columns_unchanged():
    # every fixture: tok_feat[:, :8] equals the frozen copy saved before the change (fixtures/encode_v1_feat.npz)
```

- [ ] **Step 2: Before changing anything,** save `tok_feat` for every decision fixture to `python/tests/fixtures/encode_v1_feat.npz`. Run the new tests. Expected: the mark tests FAIL and the unchanged-columns test PASSES.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cd python && uv run pytest tests/test_encode.py -v`. Expected: all PASS, including the existing hidden-info invariance tests.

### Task 6: The network reads the text, and old checkpoints still play

**Files:**
- Modify: `python/optcg_ai/model.py`
- Test: `python/tests/test_model.py`

**Interfaces:**
- Consumes: `TextTable`, `load_text_table` (Task 2), `F_TOK`, `F_TOK_V1` (Task 5).
- Produces:
  - **The reader:** `class CardTextReader(nn.Module)` with `__init__(vocab: int, d: int, layers: int = 2, heads: int = 4)` and `forward(words, values, segments) -> Tensor[n, d]`. It sums the word embedding, `Linear(1, d)` of the value and the segment embedding, runs a transformer, mean-pools over non-pad words and applies `Linear(d, d)`. Rows that are all pad give zeros.
  - **The network:** `PolicyValueNet(n_cards, d=128, layers=2, heads=4, inputs=2, vocab=0, text_len=0)`.
    - `inputs=1` is the `rocks_v1` network: `feat_proj = Linear(F_TOK_V1, d)` over `tok_feat[..., :8]`, with no reader.
    - `inputs=2` adds `self.reader` and three persistent buffers, `text_words`, `text_values` and `text_segments`, of shape `[n_cards+1, text_len]`, plus `feat_proj = Linear(F_TOK, d)`.
    - `config` gains `inputs`, `vocab` and `text_len`.
  - **Text:** `net.set_text(table: TextTable)` copies the table into the buffers.
  - **Loading:** `load(path, n_cards)` treats a config with no `inputs` key as `inputs=1`.
  - **Speed:** in `forward`, the reader runs once on `b.tok_card.unique()` (padding index 0 included) and its rows are scattered back to the tokens.

- [ ] **Step 1: Write the failing tests**

```python
def test_v1_checkpoint_gives_the_same_logits(tmp_path):
    old = PolicyValueNet(DB.size, inputs=1); torch.manual_seed(0)
    save(old, tmp_path / "v1.pt")
    blob = torch.load(tmp_path / "v1.pt"); blob["config"].pop("inputs"); torch.save(blob, tmp_path / "v1.pt")  # like rocks_v1
    net = load(tmp_path / "v1.pt", DB.size)
    b = collate([encode_fixture(fx) for fx in FIXTURES[:8]])           # 12 feature columns now
    assert torch.allclose(net(b)[0], old(b)[0])
    # and a real one, when present:
    real = REPO / "runs/rocks_v1/checkpoints/rocks@127.pt"
    if real.exists(): load(real, DB.size)(b)

def test_text_changes_a_cards_vector():
    net = text_net()   # inputs=2 with the real table, seeded
    alv = DB.index("EB05-021")
    enc = next(e for e in map(encode_fixture, FIXTURES) if alv in e.tok_card.tolist())
    b = collate([enc]); before = net(b)[0].clone()
    net.text_words[alv] = 0                                          # erase Alvida's text
    assert not torch.allclose(net(b)[0], before)

def test_reader_runs_once_per_distinct_card(monkeypatch):
    net = text_net(); rows = []
    real = net.reader.forward
    monkeypatch.setattr(net.reader, "forward", lambda w, v, s: rows.append(w.shape[0]) or real(w, v, s))
    b = collate([encode_fixture(fx) for fx in FIXTURES[:4]]); net(b)
    assert rows == [b.tok_card.unique().numel()]

def test_hidden_cards_get_no_text_and_change_nothing():
    net = text_net().eval()
    for fx in FIXTURES[:10]:
        for seed in range(3):   # scramble_hidden as in test_encode: swap the opponent's hidden cards
            same = encode_fixture(fx); scrambled = encode_fixture(fx, state=scramble_hidden(fx, seed))
            assert torch.allclose(net(collate([same]))[0], net(collate([scrambled]))[0])

def test_checkpoint_round_trip_keeps_the_text(tmp_path):
    net = text_net(); save(net, tmp_path / "v2.pt"); again = load(tmp_path / "v2.pt", DB.size)
    assert torch.equal(again.text_words, net.text_words)
```

- [ ] **Step 2: Run them:** `cd python && uv run pytest tests/test_model.py -v`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: PASS.
- [ ] **Step 5: Check the speed.** Time 200 forward passes at batch 64 on CPU for `inputs=1` and `inputs=2`, and record both in the ledger. If `inputs=2` is more than 2× slower, cache the reader's output per batch of unique ids in eval mode before moving on. Inference speed sets games per hour.

### Task 7: Buggy's copying: only inside PPO, weight 0.1, about one pass per update

**Files:**
- Modify: `python/optcg_ai/ppo.py` (`ppo_update`)
- Modify: `python/optcg_ai/train.py` (`TrainConfig`, `Trainer.__init__`, `train_step`)
- Test: `python/tests/test_ppo.py`, `python/tests/test_train.py`

**Interfaces:**
- Produces: `ppo_update(..., imitation=None, imitation_coef=0.0, imitation_passes: float = 1.0, center_advantages=True)`. Each minibatch samples `bc_k = max(1, ceil(imitation_passes * len(imitation) / total_minibatch_steps))` examples, where `total_minibatch_steps = epochs * ceil(n_steps / minibatch)`. The imitation-only branch with no trajectories is removed: no trajectories means no copy step.
- Produces: `TrainConfig.imitation_coef = 0.1` and `TrainConfig.imitation_passes = 1.0`. `Trainer.human_examples` keeps only decisions with more than one option.

- [ ] **Step 1: Write the failing tests**

```python
def test_copying_shows_his_decisions_about_once_per_update(monkeypatch):
    seen = []; monkeypatch.setattr(ppo, "_bc_loss", lambda net, im, k, dev: seen.append(k) or torch.zeros((), requires_grad=True))
    ppo_update(net, opt, trajs_with_n_steps(5000), PPOConfig(), "cpu", imitation=examples(295), imitation_coef=0.1)
    assert 295 <= sum(seen) <= 295 + len(seen)

def test_no_copy_step_without_self_play_games():
    stats = ppo_update(net, opt, [], PPOConfig(), "cpu", imitation=examples(295), imitation_coef=0.1)
    assert weights_unchanged(net)

def test_trainer_copies_only_decisions_with_a_choice(tmp_path):
    t = Trainer(TrainConfig(run="t", runs_dir=str(tmp_path), human_games=str(FIXTURE_GAMES)))
    assert all(enc.act_kind.shape[0] > 1 for enc, _ in t.human_examples)
    assert TrainConfig(run="x").imitation_coef == 0.1
```

- [ ] **Step 2: Run them:** `cd python && uv run pytest tests/test_ppo.py tests/test_train.py -v`. Expected: the new tests FAIL.
- [ ] **Step 3: Implement.** Add `"imitation_passes"` to `parse_args`'s flag list.
- [ ] **Step 4: Run them.** Expected: PASS. The existing PPO tests that relied on imitation-only steps are updated to match the new rule.

### Task 8: Rocks reuses his games for 10 updates

**Files:**
- Modify: `python/optcg_ai/imitation.py` (`HumanGameRecord`, new `human_trajectories`)
- Modify: `python/optcg_ai/selfplay.py` (`SelfPlayPolicy.act` remembers the last choice's logp and value per worker)
- Modify: `python/optcg_ai/play.py` (`HumanSessionPolicy.act` writes them, `end_game` writes `ai_update`)
- Modify: `python/optcg_ai/train.py` (`TrainConfig.human_reuse_updates = 10`, `train_step`)
- Create: `python/tests/fixtures/human_games_v1/`, a copy of the 6 files in `runs/rocks_v1/human_games/` (8.8 MB)
- Test: `python/tests/test_imitation.py`, `python/tests/test_train.py`

**Interfaces:**
- Produces: in a game record, each AI move dict gains `"logp": float` and `"value": float`, and `HumanGameRecord` gains `ai_update: int | None = None`, the trainer update of the Rocks that played. Old records load with `None`.
- Produces: `human_trajectories(records, db, decks, current_update: int, window: int) -> list[Trajectory]`. It covers every record with `ai_update is not None` and `0 <= current_update - ai_update < window`. It re-encodes the AI seat's decisions with a `RevealTracker` fed every move's log in order (both seats), exactly as in the live game. It builds `Step(enc, action=chosen, logp, value)`, and the reward is +1 if the AI seat won, otherwise -1. `Trajectory.player` is the record's AI deck name.
- Produces: `train_step` adds `human_trajectories(..., self.update, cfg.human_reuse_updates)` to the meta player's trajectories each update. Records are reloaded from disk at most once per update.

- [ ] **Step 1: Write the failing tests**

```python
def test_his_games_train_rocks_for_ten_updates_then_retire():
    rec = record_with_ai_probs(ai_update=5)
    assert [bool(human_trajectories([rec], DB, DECKS, u, 10)) for u in (4, 5, 14, 15)] == [False, True, True, False]

def test_old_records_without_rocks_probabilities_are_skipped():
    recs = HumanGameStore(FIXTURE_GAMES_V1).load_all()
    assert all(r.ai_update is None for r in recs) and human_trajectories(recs, DB, DECKS, 0, 10) == []

def test_reencoded_rocks_decisions_match_what_rocks_saw():
    # Replay one v1 record through HumanSessionPolicy with a fixed seeded net and no sim: call act() for each AI
    # move (as a Decision built from the move dict) and observe_human() for each of his, in step order. Keep the
    # record it builds (its AI moves carry the policy's own choice, logp and value), then rebuild trajectories
    # from that record and recompute each chosen action's log-prob with the same net.
    assert max(abs(recomputed - s.logp) for s in steps) < 1e-5
```

- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cd python && uv run pytest tests/test_imitation.py tests/test_train.py tests/test_play.py -v`. Expected: PASS.

### Task 9: The tripwire, "copying Zach is hurting Buggy"

**Files:**
- Modify: `python/optcg_ai/selfplay.py` (new pure function), `python/optcg_ai/train.py` (metric, state, halt)
- Test: `python/tests/test_selfplay.py`, `python/tests/test_train.py`

**Interfaces:**
- **The sureness metric:** `buggy_sureness: float`, a new `METRIC_FIELDS` column filled every update. It is the mean of the largest action probability under Buggy's updated network, over up to 512 sampled multi-option steps from that update's Buggy trajectories. Batch them in one forward pass.
- **Saved state:** `state.json` gains `"sureness_best": float | None` and `"improve_buggy_low": int`.
- **The check:** `copy_tripwire(sureness: float, best: float | None, improve_buggy: float | None, low_streak: int, update: int, eval_games: int, copying: bool) -> tuple[str | None, float | None, int]`. It returns `(reason, new_best, new_low_streak)`. Two rules:
  1. A reason when `copying and best is not None and sureness < best - 0.10`.
  2. A reason when `copying and update >= 50` and `improve_buggy < 0.5 - 1.96 * sqrt(0.5 / eval_games) / 2` on two evals in a row.
  - Both reasons start with `"copying Zach is hurting Buggy: "` followed by the numbers.
  - When `copying` is false it never trips.
- **Halting:** the check runs at every eval. A reason sets `exit_code = 6` and `halt_reason`, and `write_halt` records it as other halts do. README: restarting after this halt needs Zach's decision and a setting change, run with `--retry-unchanged`.

- [ ] **Step 1: Write the failing tests**

```python
def test_a_drop_of_more_than_ten_points_trips():
    reason, _, _ = copy_tripwire(0.62, 0.73, None, 0, 20, 40, True)
    assert reason.startswith("copying Zach is hurting Buggy: ")

def test_a_drop_of_nine_points_does_not():
    assert copy_tripwire(0.64, 0.73, None, 0, 20, 40, True)[0] is None

def test_improve_buggy_is_ignored_before_update_50():
    assert copy_tripwire(0.7, 0.7, 0.2, 1, 40, 40, True)[0] is None

def test_two_low_improve_buggy_evals_in_a_row_trip():
    r1, b, s = copy_tripwire(0.7, 0.7, 0.35, 0, 60, 40, True); assert r1 is None and s == 1
    r2, _, _ = copy_tripwire(0.7, b, 0.35, s, 70, 40, True); assert r2 is not None

def test_never_trips_without_copying():
    assert copy_tripwire(0.1, 0.9, 0.0, 5, 100, 40, False)[0] is None

def test_tripwire_baseline_survives_resume(tmp_path):
    t = Trainer(TrainConfig(run="r", runs_dir=str(tmp_path)))
    t.sureness_best, t.improve_buggy_low = 0.71, 1; t._checkpoint()
    again = Trainer(TrainConfig(run="r", runs_dir=str(tmp_path), resume=True))
    assert (again.sureness_best, again.improve_buggy_low) == (0.71, 1)
```

- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** `cd python && uv run pytest tests/test_selfplay.py tests/test_train.py -v`. Expected: PASS.

### Task 10: Play sessions change neither AI; the you bot is rebuilt and gated

**Files:**
- Modify: `python/optcg_ai/play.py` (module docstring, `PlayConfig`, `Session.after_game`, `learn_from_session` replaced by `rebuild_you_bot`, `write_report`, `main`, `measure_buggy_winrate` replaced by `measure_winrate`)
- Modify: `python/optcg_ai/train.py` (`_you_prob` reads the admission file)
- Test: `python/tests/test_play.py`, `python/tests/sim/test_play_smoke.py`

**Interfaces:**
- **Config:** `PlayConfig` drops `buggy_bc_epochs` and the Rocks PPO step. It keeps `you_bc_epochs = 8` and `bc_batch = 64`, and `measure_games` defaults to 200.
- **After each game:** `Session.after_game(record)` takes no Rocks trajectory. It saves the record, with `ai_update = self.update`, and updates the play record and notification as before.
- **The you bot:** `Session.rebuild_you_bot() -> tuple[float, int]`.
  - First it rebuilds the bot from the current Buggy's weights with a fresh Adam, copies all earlier sessions' multi-option decisions, and scores it on this session's decisions. That score is the held-out accuracy.
  - Then it rebuilds again from Buggy, copies every saved decision (`imitation_steps(n, bc_batch, you_bc_epochs)`), and saves `you@latest.pt`.
  - It returns `(heldout_accuracy, n_decisions)`.
- **Measuring:** `measure_winrate(a_ckpt: Path, b_ckpt: Path, a_deck: str, b_deck: str, games: int, workers: int = 4) -> float` returns deck a's win rate with seats alternating. It loads any checkpoint version through `model.load`.
- **Admission:** after `rebuild_you_bot`, `main` measures you against Rocks and Buggy against Rocks over `measure_games` each. It writes `checkpoints/you_admission.json` = `{"update", "you", "buggy", "games", "admitted": you >= buggy}`.
- **The trainer:** `Trainer._you_prob()` returns `cfg.you_prob` only when that file exists and says `admitted`.
- **The report:** `write_report(run_dir, run, results, you_acc, n_decisions, you_rate, buggy_rate, games, admitted) -> Path` gives the record, the held-out accuracy, both win rates with ±95% (`_ci`), and the admission. It has no before/after section.

- [ ] **Step 1: Write the failing tests**

```python
def test_a_play_session_changes_neither_ai(small_run):
    before = {n: file_hash(small_run / "checkpoints" / f"{n}@latest.pt") for n in ("rocks", "buggy_user")}
    session = Session(PlayConfig(run=small_run.name, runs_dir=str(small_run.parent)))
    for rec in two_fixture_records(): session.after_game(rec)
    session.rebuild_you_bot()
    assert {n: file_hash(small_run / "checkpoints" / f"{n}@latest.pt") for n in before} == before

def test_ai_moves_keep_probability_value_and_update(small_run):
    rec = only_saved_record(small_run)
    assert rec.ai_update == STATE_UPDATE and all({"logp", "value"} <= m.keys() for m in rec.moves if m["by"] == "ai")

def test_the_you_bot_starts_from_the_current_buggy(small_run, monkeypatch):
    # stub imitation_update to do nothing: you@latest weights == buggy_user@latest weights after rebuild_you_bot

def test_the_you_bot_is_admitted_only_when_it_wins_as_often_as_buggy(small_run, monkeypatch):
    for you, buggy, admitted in ((0.10, 0.11, False), (0.11, 0.11, True)):
        stub_measure(monkeypatch, you=you, buggy=buggy); run_main(small_run)
        assert json.loads((small_run / "checkpoints/you_admission.json").read_text())["admitted"] is admitted

def test_trainer_skips_the_you_bot_until_admitted(tmp_path):
    t = trainer_with_you_bot(tmp_path)               # you@latest.pt exists and human games are present
    assert t._you_prob() == 0.0
    write_admission(tmp_path, admitted=False); assert t._you_prob() == 0.0
    write_admission(tmp_path, admitted=True); assert t._you_prob() == 0.2

def test_session_with_no_finished_games_leaves_the_you_bot_alone(small_run):
    # two broken games end the session: you@latest.pt and you_admission.json unchanged (or still absent)
```

- [ ] **Step 2: Run them:** `cd python && uv run pytest tests/test_play.py -v`. Expected: the new tests FAIL. Remove the tests for the per-game Rocks step and the post-session Buggy copy, since that behaviour is gone.
- [ ] **Step 3: Implement.** Update `test_play_smoke.py`'s flags: drop `--buggy-bc-epochs`, and add `--measure-games 4`.
- [ ] **Step 4: Run** `uv run pytest tests/test_play.py -v` and then `uv run pytest -m sim tests/sim/test_play_smoke.py -v`. Expected: PASS.

### Task 11: Misplay detectors, Alvida checks and sureness over recorded games

**Files:**
- Create: `python/optcg_ai/misplays.py`
- Test: `python/tests/test_misplays.py` (uses `fixtures/human_games_v1/` from Task 8)

**Interfaces:**
- Consumes: `HumanGameRecord`-shaped records (moves with `by`, `actor`, `state`, `actions`, `chosen`, `log`), and `load_card_text` (Task 2) to know which effects say "during this battle" and which remove characters.
- Produces: `count_misplays(records, seat_of: Callable[[HumanGameRecord], int]) -> Counter` with keys:
  - `attaches`, `don_after_attack`, `don_on_new_character`;
  - `attacks`, `attack_into_higher_power`;
  - `counters_used`, `counter_cant_save`;
  - `battle_boosts`, `boost_outside_battle`;
  - `removals`, `removal_into_active_kyo`.
- Produces: `alvida_checks(records, seat_of) -> dict` with keys `offered`, `taken`, `in_hand_at_discard` and `discarded`.
- Produces: `sureness(net, examples) -> float`, the mean largest action probability over multi-option decisions.

**Definitions**, applied to the chosen move of the counted seat:
- **`don_after_attack`:** an `attach` on its own turn whose target is `rested`.
- **`don_on_new_character`:** an `attach` whose target is a character (not the leader) with `sick`.
- **`attack_into_higher_power`:** the attacker's power is less than the power of the target picked at the next `Attack_SelectingTarget` decision by the same seat.
- **`counter_cant_save`:** at `Attack_WaitOnCounters`, the seat presses `ResolveAttack` with `counter_amount > 0`, and the attacker's power is at least the defender's power plus `counter_amount`.
- **`boost_outside_battle`:** while resolving an effect whose source card's effect text contains "during this battle", the seat picks its own card that is neither `state.attacker` nor `state.defender`.
- **`removal_into_active_kyo`:** while resolving an effect whose source text contains "bottom of the owner's deck", "K.O." or "to the owner's hand", the seat picks an opponent character while an un-silenced `OP17-045` is on the opponent's field.
- **Alvida offered:** an option whose card is `EB05-021` and whose pick then did "Reveal and Draw" or "Deploy", judged by the next move's `[You]` / `[Opponent]` log line. **Taken:** that option was chosen.
- **Alvida discarded:** chosen at a pick whose next log line says "Discard" or "Trash", with Alvida among the options. **`in_hand_at_discard`:** such picks where Alvida was offered.

- [ ] **Step 1: Write the failing tests.** These are regression tests on his 6 games, using the numbers measured on 2026-11-07.

```python
AI = lambda r: 1 - r.human_seat; HIM = lambda r: r.human_seat

def test_rocks_misplays_in_his_first_batch():
    c = count_misplays(RECS, AI)
    assert (c["don_after_attack"], c["don_on_new_character"], c["attaches"]) == (6, 5, 22)
    assert (c["attack_into_higher_power"], c["attacks"]) == (9, 36)
    assert (c["counter_cant_save"], c["counters_used"]) == (1, 3)
    assert c["boost_outside_battle"] == 2          # Linlin's +1000 to the leader, twice

def test_his_own_play_in_the_same_games():
    c = count_misplays(RECS, HIM)
    assert (c["don_after_attack"], c["attack_into_higher_power"], c["counter_cant_save"]) == (0, 1, 0)

def test_alvida_in_his_games():
    a = alvida_checks(RECS, HIM)
    assert (a["offered"], a["taken"]) == (16, 15)
    assert (a["discarded"], a["in_hand_at_discard"]) == (1, 33)
```

  The counts come from the 2026-11-07 analysis:
  - 6 of 6 taken from searches and 9 of 10 played, so 15 of 16 offered.
  - At counter discards he never picked Alvida (0 of 11).
  - At trash-from-hand costs he picked it once (1 of 22). If an implementation detail legitimately shifts a count by one, for example where a reveal sits relative to the next log line, ledger a ruling that names the decision. Don't silently edit the number.

- [ ] **Step 2: Run them:** `cd python && uv run pytest tests/test_misplays.py -v`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run them.** Expected: PASS.

### Task 12: The training report

**Files:**
- Create: `python/optcg_ai/report.py`, `scripts/report.sh`
- Test: `python/tests/test_report.py`, `python/tests/sim/test_report_smoke.py`

**Interfaces:**
- Consumes: `measure_winrate` (Task 10), `count_misplays` / `alvida_checks` / `sureness` (Task 11), `check_decks` (Task 3) and `model.load` (Task 6).
- Produces: `record_games(a_ckpt, b_ckpt, a_deck, b_deck, games, out_dir: Path) -> list[HumanGameRecord]`. It plays headless games with seats alternating, records every move of both seats in the human-record format (`human_seat` is set to deck b's seat so that `seat_of` works), and deletes `out_dir` when done to keep disk bounded.
- Produces: `write_training_report(run: str, old: str = "rocks_v1@127", games: int = 200, sample: int = 100, runs_dir: Path = REPO / "runs") -> Path`, which writes `runs/<run>/reports/<date-time>.md`. It contains, in order:
  1. **Self-play:** Rocks's win rate (the last 500 from `metrics.csv`) against 0.453.
  2. **New against old,** each with ±95%: new Buggy against old Rocks, and new Rocks against old Buggy, over `games` each. The old-against-old rate is shown too.
  3. **"Today's level":** reached only if new Buggy ≥ 0.11 against old Rocks **and** new Rocks ≥ 0.89 against old Buggy; otherwise "not reached: Zach decides whether to train on".
  4. **Misplay counts** (Task 11 keys, as "n of m") for three groups: new self-play (`sample` games), old self-play (`sample` games), and his saved games (both sides).
  5. **Alvida:** the new and old self-play `alvida_checks`; plus new Buggy's mean chance on his Alvida decisions, labelled "trained on these: may be memory".
  6. **Sureness:** Buggy's on its own self-play decisions, new and old.
  7. **Text cross-check mismatches** for both decks.

- [ ] **Step 1: Write the failing tests**

```python
def test_report_sections_and_verdict(tmp_path, monkeypatch):
    stub_measurements(monkeypatch, new_buggy=0.12, new_rocks=0.90); stub_records(monkeypatch)
    text = write_training_report("t", runs_dir=tmp_path).read_text()
    for heading in ("Self-play", "New against old", "Today's level", "Misplays", "Alvida", "Sureness", "Card text"):
        assert heading in text
    assert "Today's level: reached" in text

def test_report_says_not_reached_when_buggy_is_short(tmp_path, monkeypatch):
    stub_measurements(monkeypatch, new_buggy=0.10, new_rocks=0.95)
    assert "not reached: Zach decides whether to train on" in write_training_report("t", runs_dir=tmp_path).read_text()

@pytest.mark.sim
def test_a_tiny_report_runs_end_to_end(tmp_path):   # 2 games each, sample 2, against rocks_v1@127 when present
```

- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.** `scripts/report.sh --run rocks_v2` wraps `uv run python -m optcg_ai.report`.
- [ ] **Step 4: Run** `uv run pytest tests/test_report.py -v`, then `uv run pytest -m sim tests/sim/test_report_smoke.py -v`. Expected: PASS.

### Task 13: Wire up `rocks_v2` (with the first run's budget) and docs

**Files:**
- Modify: `python/optcg_ai/train.py` (`TrainConfig.max_games: int | None`; nets built with `inputs=2` plus `set_text(load_text_table(db))`; `_frozen` and `warm_start` use `model.load`)
- Modify: `scripts/train.sh` (no change expected beyond flags), `README.md`, `docs/roadmap.md`
- Test: `python/tests/test_train.py`, `python/tests/sim/test_train_smoke.py`

**Interfaces:**
- **Budget:** `TrainConfig.max_games` stops the loop once `self.games >= max_games`. The three limits (`max_updates`, `max_hours`, `max_games`) move into `Trainer._should_stop() -> bool`, which the loop calls. The first run's command is:

  ```bash
  scripts/train.sh --run rocks_v2 --max-games 12400 --max-hours 5
  ```

- **Fresh runs:** a new run writes `inputs: 2` nets. `--resume` loads them with their text buffers.

- [ ] **Step 1: Write the failing tests**

```python
def test_a_new_run_reads_card_text(tmp_path):
    t = Trainer(TrainConfig(run="v2", runs_dir=str(tmp_path)))
    assert all(n.config["inputs"] == 2 and n.text_words.any() for n in t.nets.values())

def test_max_games_stops_the_run(tmp_path):
    t = Trainer(TrainConfig(run="v2", runs_dir=str(tmp_path), max_games=12400))
    t.games = 12399; assert not t._should_stop()
    t.games = 12400; assert t._should_stop()
```

- [ ] **Step 2: Run them.** Expected: FAIL.
- [ ] **Step 3: Implement.** Then seed the new run with his first batch. Copy `runs/rocks_v1/human_games/*.json` into `runs/rocks_v2/human_games/`, and `runs/rocks_v1/play_record.json` into `runs/rocks_v2/`. His 295 decisions then feed Buggy's pull and the you bot, and going first keeps alternating. These old records have no Rocks probabilities, so Task 8 skips them for Rocks. Nothing in `rocks_v1` is moved or deleted. Update the docs:
  - **README:** fetching card text; what the AI sees (text, battle marks); play sessions no longer change the AIs; the you bot's admission; the tripwire and its restart rule; `scripts/report.sh`; the first-run command above.
  - **Roadmap:** this rework under milestone 2.
- [ ] **Step 4: Run the full suites:** `cd python && uv run pytest`, then `uv run pytest -m sim`. Expected: all pass. The two window tests that need his screen may be skipped. `test_train_smoke.py` must train 2 updates of an `inputs=2` net in the real sim.
- [ ] **Step 5: Stop.** Don't start `rocks_v2`'s real run. Report to Zach: what was built, the speed numbers from Task 6, the text cross-check mismatches from Task 3, the effect-target result from Task 4, and the command above. He decides when it runs.
