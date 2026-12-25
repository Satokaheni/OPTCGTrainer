#!/usr/bin/env python3
"""Writes cards/printed-names.tsv: the name each card has in print, by card id, read from the
official card list (data/card_text_checks.jsonl) first, then data/card_text_1.46b.jsonl, then
data/card_text.jsonl. The engine compares and shows these names, so one printed name is one name
whatever the sim's data spells. Run it from engine/ after a new card text arrives:
    python3 -I tools/printed_names.py ../data
"""
import json
import sys
from pathlib import Path

HEADER = """# The name each card has in print, by card id: the official card list (data/card_text_checks.jsonl) first, then
# data/card_text_1.46b.jsonl, then data/card_text.jsonl. Made by tools/printed_names.py. A card with no line here
# keeps the name of the sim's data. The engine reads this at load: every name it compares or shows is the printed one.
"""

SOURCES = ["card_text_checks.jsonl", "card_text_1.46b.jsonl", "card_text.jsonl"]

# One name printed two ways by the text files, none of them in the official list: the spelling kept for each.
# "Mr. 9" is the sim's own spelling of all three cards. The sim spells both Navy cards "Zephyr", which would make
# them the other cards named "Zephyr" (Z's), so the Navy cards keep the text's "(Navy)" in the spelling of
# OP06-074. Each is for Zach to confirm (the report of round 2, fix round 1).
ONE_SPELLING = {"Mr.9": "Mr. 9", "Zephyr(Navy)": "Zephyr (Navy)"}


def read(path):
    names = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.strip():
            card = json.loads(line)
            names[card["id"]] = card["name"]
    return names


def main(data, out=None):
    merged = {}
    for source in reversed(SOURCES):
        merged.update(read(Path(data) / source))
    official = read(Path(data) / SOURCES[0])
    merged = {i: n if i in official else ONE_SPELLING.get(n, n) for i, n in merged.items()}
    lines = [f"{i}\t{n}" for i, n in sorted(merged.items())]
    out = Path(out) if out else Path(__file__).resolve().parent.parent / "cards" / "printed-names.tsv"
    out.write_text(HEADER + "\n".join(lines) + "\n", encoding="utf-8")
    print(f"{len(lines)} names written to {out}")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "../data")
