/// A card's id in this game, numbered the way the sim numbers them: leaders are `1` and `-1`, deck
/// cards `10, 20, …` in decklist order, seat 1 negative.
pub type Uid = i32;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Seat {
    P0,
    P1,
}

impl Seat {
    pub const BOTH: [Seat; 2] = [Seat::P0, Seat::P1];

    pub fn other(self) -> Seat {
        match self {
            Seat::P0 => Seat::P1,
            Seat::P1 => Seat::P0,
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ZoneKind {
    Deck,
    Hand,
    Characters,
    Leader,
    Stage,
    Life,
    Trash,
}

impl ZoneKind {
    pub const ALL: [ZoneKind; 7] = [
        ZoneKind::Deck,
        ZoneKind::Hand,
        ZoneKind::Characters,
        ZoneKind::Leader,
        ZoneKind::Stage,
        ZoneKind::Life,
        ZoneKind::Trash,
    ];

    /// Open areas (CR 3-5-2, 3-6-2, 3-7-2, 3-8-2). Life is a secret area whose cards an effect can
    /// turn face-up one by one (CR 3-10-2), so that is tracked per card.
    pub fn is_open(self) -> bool {
        matches!(
            self,
            ZoneKind::Characters | ZoneKind::Leader | ZoneKind::Stage | ZoneKind::Trash
        )
    }

    pub fn index(self) -> usize {
        self as usize
    }
}
