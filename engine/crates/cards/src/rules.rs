use std::collections::{BTreeSet, HashMap};

use serde::Deserialize;

/// The sim's deck rules, as the bridge wrote them to a set's `rules.json`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    pub formats: Vec<Format>,
    /// A set's block number, by the set's name (`ST37`).
    pub blocks: HashMap<String, u16>,
    /// Cards a deck may hold in any number.
    pub any_number: BTreeSet<String>,
    /// For a leader, the cards it refuses.
    pub leader_refuses: HashMap<String, BTreeSet<String>>,
    /// A card category's name, by its number.
    pub categories: HashMap<u16, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Format {
    pub name: String,
    pub banned_blocks: Vec<u16>,
    pub banned_sets: Vec<String>,
    pub banned_cards: Vec<String>,
    /// Two cards that may not share a deck.
    pub banned_pairs: Vec<(String, String)>,
}

#[derive(Deserialize)]
struct RawRules {
    #[serde(default)]
    formats: Vec<RawFormat>,
    #[serde(default)]
    blocks: HashMap<String, u16>,
    #[serde(default)]
    any_number: BTreeSet<String>,
    #[serde(default)]
    leader_refuses: HashMap<String, BTreeSet<String>>,
    #[serde(default)]
    categories: HashMap<String, String>,
}

/// One entry of the sim's `Formats`, as `JsonUtility.ToJson` writes it. The two pair lists are
/// parallel: entry `i` of one is banned with entry `i` of the other.
#[derive(Deserialize)]
struct RawFormat {
    #[serde(rename = "formatName", default)]
    name: String,
    #[serde(rename = "bannedBlocks", default)]
    banned_blocks: Vec<u16>,
    #[serde(rename = "bannedSets", default)]
    banned_sets: Vec<String>,
    #[serde(rename = "bannedCards", default)]
    banned_cards: Vec<String>,
    #[serde(rename = "bannedPair1", default)]
    pair_first: Vec<String>,
    #[serde(rename = "bannedPair2", default)]
    pair_second: Vec<String>,
}

impl Rules {
    pub fn parse(json: &str) -> Result<Rules, String> {
        let raw: RawRules = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let formats = raw
            .formats
            .into_iter()
            .map(|f| {
                if f.pair_first.len() != f.pair_second.len() {
                    return Err(format!(
                        "format {}: bannedPair1 has {} cards and bannedPair2 has {}",
                        f.name,
                        f.pair_first.len(),
                        f.pair_second.len()
                    ));
                }
                Ok(Format {
                    name: f.name,
                    banned_blocks: f.banned_blocks,
                    banned_sets: f.banned_sets,
                    banned_cards: f.banned_cards,
                    banned_pairs: f.pair_first.into_iter().zip(f.pair_second).collect(),
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let categories = raw
            .categories
            .into_iter()
            .map(|(number, name)| {
                number
                    .parse::<u16>()
                    .map(|n| (n, name))
                    .map_err(|_| format!("category {number:?} is not a number"))
            })
            .collect::<Result<HashMap<_, _>, _>>()?;
        Ok(Rules {
            formats,
            blocks: raw.blocks,
            any_number: raw.any_number,
            leader_refuses: raw.leader_refuses,
            categories,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pair_lists_zip_into_pairs() {
        let rules = Rules::parse(
            r#"{"formats":[{"formatName":"Western","bannedBlocks":[1],"bannedCards":["A-001"],"bannedSets":["ST37"],
                "bannedPair1":["X-001","X-002"],"bannedPair2":["Y-001","Y-002"],"bHidden":false}],
                "blocks":{"ST37":5},"any_number":["OP01-075"],"leader_refuses":{"OP12-001":["EB05-001"]},
                "categories":{"28":"BlackbeardPirates"}}"#,
        )
        .expect("parses");
        let western = &rules.formats[0];
        assert_eq!(western.name, "Western");
        assert_eq!(western.banned_blocks, [1]);
        assert_eq!(western.banned_sets, ["ST37"]);
        assert_eq!(western.banned_cards, ["A-001"]);
        assert_eq!(
            western.banned_pairs,
            [("X-001".to_owned(), "Y-001".to_owned()), ("X-002".to_owned(), "Y-002".to_owned())]
        );
        assert_eq!(rules.blocks["ST37"], 5);
        assert!(rules.any_number.contains("OP01-075"));
        assert!(rules.leader_refuses["OP12-001"].contains("EB05-001"));
        assert_eq!(rules.categories[&28], "BlackbeardPirates");
    }

    #[test]
    fn pair_lists_of_different_lengths_are_refused() {
        let err = Rules::parse(r#"{"formats":[{"formatName":"W","bannedPair1":["A"],"bannedPair2":[]}]}"#)
            .expect_err("refused");
        assert!(err.contains("bannedPair1"), "{err}");
    }

    #[test]
    fn a_category_number_must_be_a_number() {
        assert!(Rules::parse(r#"{"categories":{"x":"Y"}}"#).is_err());
    }
}
