use serde::Deserialize;

/// One line of `card_text.jsonl`, minus the id it is keyed by.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct CardText {
    pub name: String,
    pub category: String,
    pub types: Vec<String>,
    pub attribute: Vec<String>,
    pub effect: String,
    pub trigger: String,
}

#[derive(Deserialize)]
pub(crate) struct TextLine {
    pub id: String,
    #[serde(flatten)]
    pub text: CardText,
}
