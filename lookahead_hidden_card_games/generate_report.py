#!/usr/bin/env python3
"""Build report.md from the deep-research JSON results.

Items are listed in outline.yaml order. Fields come from fields.yaml, grouped by category.
Values marked [uncertain] or listed in a file's `uncertain` array are left out of the body
and named under "Not confirmed" for that item.
"""

import json
import re
from pathlib import Path

import yaml

HERE = Path(__file__).resolve().parent

CATEGORY_MAPPING = {
    "Basic Info": ["basic_info", "Basic Info"],
    "Search Method": ["search_method", "Search Method"],
    "Net Integration": ["net_integration", "Net Integration"],
    "Cost and Scale": ["cost_and_scale", "Cost and Scale"],
    "Selective Search": ["selective_search", "Selective Search"],
    "Results": ["results", "Results"],
    "Fair Play": ["fair_play", "Fair Play"],
    "Relevance": ["relevance", "Relevance"],
    "Technical Features": ["technical_features", "technical_characteristics", "Technical Features"],
    "Performance Metrics": ["performance_metrics", "performance", "Performance Metrics"],
    "Milestone Significance": ["milestone_significance", "milestones", "Milestone Significance"],
    "Business Info": ["business_info", "commercial_info", "Business Info"],
    "Competition & Ecosystem": ["competition_ecosystem", "competition", "Competition & Ecosystem"],
    "History": ["history", "History"],
    "Market Positioning": ["market_positioning", "market", "Market Positioning"],
}
NESTED_KEYS = {k for keys in CATEGORY_MAPPING.values() for k in keys}
INTERNAL_KEYS = {"_source_file", "uncertain"}
UNCERTAIN = "[uncertain]"


def slugify(name):
    return re.sub(r"[^A-Za-z0-9_]", "", name.replace(" ", "_"))


def load_fields(path):
    data = yaml.safe_load(path.read_text(encoding="utf-8"))
    cats = data.get("field_categories") or data.get("categories") or []
    return [(c.get("name", c.get("category", "Other")), [f["name"] for f in c.get("fields", [])]) for c in cats]


def lookup(data, field, category):
    """Top level, then the category's mapped keys, then any nested dict."""
    if field in data:
        return data[field]
    for key in CATEGORY_MAPPING.get(category, [category]):
        sub = data.get(key)
        if isinstance(sub, dict) and field in sub:
            return sub[field]
    for v in data.values():
        if isinstance(v, dict) and field in v:
            return v[field]
    return None


def all_keys(data):
    keys = set()
    for k, v in data.items():
        if k in NESTED_KEYS and isinstance(v, dict):
            keys |= set(v)
        else:
            keys.add(k)
    return keys


def is_uncertain(value):
    return UNCERTAIN in json.dumps(value, ensure_ascii=False)


def is_empty(value):
    return value is None or (isinstance(value, (str, list, dict)) and not value)


def fmt(value, depth=0):
    """Markdown for one value. Long strings become their own paragraph."""
    pad = "  " * depth
    if isinstance(value, str):
        return value.strip()
    if isinstance(value, (int, float, bool)):
        return str(value)
    if isinstance(value, dict):
        return "\n".join(f"{pad}- **{k}**: {fmt(v, depth + 1)}" for k, v in value.items())
    if isinstance(value, list):
        if all(isinstance(x, dict) for x in value):
            return "\n".join(
                f"{pad}- " + " | ".join(f"{k}: {fmt(v, depth + 1)}" for k, v in x.items()) for x in value
            )
        parts = [fmt(x, depth + 1) for x in value]
        if all(len(p) <= 60 and "\n" not in p for p in parts) and sum(map(len, parts)) <= 200:
            return ", ".join(parts)
        return "\n".join(f"{pad}- {p}" for p in parts)
    return str(value)


def field_block(field, value):
    text = fmt(value)
    title = field.replace("_", " ").capitalize()
    if "\n" in text or len(text) > 100:
        return f"**{title}**\n\n{text}\n"
    return f"**{title}**: {text}\n"


def main():
    outline = yaml.safe_load((HERE / "outline.yaml").read_text(encoding="utf-8"))
    out_dir = (HERE / outline.get("execution", {}).get("output_dir", "./results")).resolve()
    if not out_dir.is_dir():
        out_dir = (HERE.parent / outline["execution"]["output_dir"]).resolve()
    categories = load_fields(HERE / "fields.yaml")
    defined = {f for _, fs in categories for f in fs}

    items = []
    for it in outline["items"]:
        path = out_dir / f"{slugify(it['name'])}.json"
        items.append((it, json.loads(path.read_text(encoding="utf-8")) if path.exists() else None))

    lines = [f"# Look-ahead for hidden-card games: research report", ""]
    lines += [outline["topic"].strip(), ""]
    done = sum(1 for _, d in items if d is not None)
    lines += [f"{done} of {len(items)} items researched. Values the research agents could not confirm are left out of "
              "each item's body and named under \"Not confirmed\".", ""]
    lines += ["## Contents", ""]
    for n, (it, _) in enumerate(items, 1):
        lines.append(f"{n}. [{it['name']}](#item-{n})")
    lines.append("")

    for n, (it, data) in enumerate(items, 1):
        lines += [f'<a id="item-{n}"></a>', f"## {n}. {it['name']}", "", f"*{it.get('category', '')}*", ""]
        if data is None:
            lines += ["No result file.", ""]
            continue
        listed = set(data.get("uncertain") or [])
        skipped = []
        for cat, fields in categories:
            blocks = []
            for field in fields:
                value = lookup(data, field, cat)
                if is_empty(value):
                    continue
                if field in listed or is_uncertain(value):
                    skipped.append(field)
                    continue
                blocks.append(field_block(field, value))
            if blocks:
                lines += [f"### {cat}", ""] + blocks
        extra = sorted(all_keys(data) - defined - INTERNAL_KEYS - NESTED_KEYS)
        extra_blocks = [field_block(k, data[k]) for k in extra if not is_empty(data[k]) and not is_uncertain(data[k])]
        if extra_blocks:
            lines += ["### Other Info", ""] + extra_blocks
        if skipped:
            lines += ["### Not confirmed", ""] + [f"- {f}" for f in skipped] + [""]

    report = HERE / "report.md"
    report.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {report} ({done}/{len(items)} items)")


if __name__ == "__main__":
    main()
