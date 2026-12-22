# Ledger: fresh training

- **2026-12-19:** Zach approved the design and one download of official card text ("Approve both").
- **2026-12-19, Task 1:** download started into `data/card_text_1.46b.jsonl`, calling `fetch_all` directly because the script's own main would overwrite `data/card_text.jsonl`.
- **22:56, Task 1:** done. 3,004 cards, 972 KB; the old file is unchanged (sha256 checked). Every card in Zach's decks has text. 83 of the sim's 3,087 cards have none on the official list, 53 promos (P-) and 30 from EB06; they read as stats only until it adds them. The text of 7 older cards changed.
- **22:57:** Zach puts the engine first: every card and the deck builder. Tasks 2 to 8 are on hold. The plan's review goes on.
- **Plan review (opus):** 3 Critical, 9 Important, 3 Minor; all 15 taken into the plan. The critical ones were leak tests that couldn't see a leak through the event history, through the stored deck list, or through phase changes.
- **2026-12-20, correction:** the "changed text" of 7 older cards is only web page leftovers, not new wording (found by the Rust session, checked here). Cleaning them while reading is now part of Task 1, so Task 1 isn't fully done.
