//! A card's official text, for the hover and select panel.

use optcg_cards::{CardDb, CardIdx, CardKind, Color};

#[derive(Clone, Debug, PartialEq)]
pub struct CardDetail {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub cost: i8,
    pub power: i32,
    pub counter: i32,
    pub colors: Vec<String>,
    pub types: Vec<String>,
    pub effect: String,
    pub trigger: String,
}

pub fn card_detail(db: &CardDb, card: CardIdx) -> CardDetail {
    let def = db.def(card);
    let kind = match def.kind {
        CardKind::Leader => "Leader",
        CardKind::Character => "Character",
        CardKind::Event => "Event",
        CardKind::Stage => "Stage",
    };
    let text = def.text.as_ref();
    CardDetail {
        id: def.id.clone(),
        name: def.name.clone(),
        kind: kind.to_owned(),
        cost: def.cost,
        power: def.power,
        counter: def.counter,
        colors: def
            .colors
            .iter()
            .map(|&c| color_name(c).to_owned())
            .collect(),
        types: text.map(|t| t.types.clone()).unwrap_or_default(),
        effect: text.map(|t| t.effect.clone()).unwrap_or_default(),
        trigger: text.map(|t| t.trigger.clone()).unwrap_or_default(),
    }
}

fn color_name(color: Color) -> &'static str {
    match color {
        Color::Red => "Red",
        Color::Green => "Green",
        Color::Blue => "Blue",
        Color::Purple => "Purple",
        Color::Black => "Black",
        Color::Yellow => "Yellow",
    }
}
