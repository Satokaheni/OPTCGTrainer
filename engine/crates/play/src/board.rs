//! The table as one seat sees it, as plain data. `build_board` reads the seat's own view and the
//! few open facts a battle shows; with `show_all` off, no card the seat can't know changes it.

use std::collections::BTreeSet;

use optcg_cards::{CardDb, CardIdx, CardKind};
use optcg_core::keywords::{has_blocker, has_rush};
use optcg_core::Action;
use optcg_core::view::{CardView, SeatView, SideView};
use optcg_core::{DonSpot, Game, Phase, Seat, Uid, ZoneKind};

use crate::options::{OptionView, my_options};
use crate::popup::{PopUp, Seen, popup};
use crate::step::{ManyPicks, StepLine, many_picks, step_line};

/// One card as a box on the table. `uid` is `None` for a card the engine doesn't name to the seat
/// (a trash card, a face-up Life card, the bot's known hand), so the box can't be acted on.
#[derive(Clone, Debug, PartialEq)]
pub struct CardBox {
    pub uid: Option<Uid>,
    pub card: CardIdx,
    pub name: String,
    pub kind: CardKind,
    pub cost: i8,
    pub power: i32,
    pub counter: i32,
    pub don: u8,
    pub rested: bool,
    pub sick: bool,
    /// Its effects are negated.
    pub silenced: bool,
    /// An effect stops this Leader or Character on the field attacking. Being rested or just
    /// played is not this.
    pub cant_attack: bool,
    /// An effect stops this Character being rested: it can't attack or block, and no ability can
    /// rest it. Its own mark, apart from `cant_attack`.
    pub cant_rest: bool,
    /// It has [Blocker] now, printed or given, and isn't negated.
    pub blocker: bool,
    /// It has [Rush] now, so being just played (`sick`) doesn't stop it attacking.
    pub rush: bool,
    pub actionable: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SideBoard {
    pub leader: CardBox,
    pub characters: Vec<CardBox>,
    pub stage: Vec<CardBox>,
    pub hand: Vec<CardBox>,
    pub hand_count: u8,
    pub life_count: u8,
    pub life_face_up: Vec<CardBox>,
    /// The place of each card of `life_face_up` among the Life cards, 0 for the top one.
    pub life_face_up_at: Vec<u8>,
    pub deck_count: u8,
    pub trash: Vec<CardBox>,
    pub don_active: u8,
    pub don_rested: u8,
    /// Of the active and the rested DON!!, how many an effect holds (they stay as they are in
    /// their owner's next Refresh Phase).
    pub don_held_active: u8,
    pub don_held_rested: u8,
    pub don_deck: u8,
    /// The piles of this side's cost area and the Leaders and Characters holding DON!! that take a
    /// click now, each with the option it sends. One DON!! per click.
    pub don_picks: Vec<DonPick>,
}

/// A kind of DON!! the effect asking me may choose now, and the option that chooses one.
#[derive(Clone, Debug, PartialEq)]
pub struct DonPick {
    pub spot: DonSpot,
    pub index: usize,
    pub label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Battle {
    pub attacker: Uid,
    pub defender: Option<Uid>,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Tray {
    pub title: String,
    pub cards: Vec<CardBox>,
}

/// The cards I'm putting back in a deck, in the order they go if kept as laid out. The left end
/// ends up nearest the top. `to_bottom` says they go to the bottom of the deck, else on top.
#[derive(Clone, Debug, PartialEq)]
pub struct ArrangeView {
    pub cards: Vec<CardBox>,
    pub to_bottom: bool,
}

/// Everything show-everything adds, top card first.
#[derive(Clone, Debug, PartialEq)]
pub struct Hidden {
    pub my_deck: Vec<CardBox>,
    pub my_life: Vec<CardBox>,
    pub opp_deck: Vec<CardBox>,
    pub opp_life: Vec<CardBox>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Board {
    pub turn: u32,
    pub my_turn: bool,
    pub phase: Phase,
    pub my_decision: bool,
    pub status: String,
    pub me: SideBoard,
    pub opp: SideBoard,
    pub battle: Option<Battle>,
    pub tray: Option<Tray>,
    pub resolving: Option<CardBox>,
    /// My put-back, while I decide it. Never the bot's: those cards are hidden from me.
    pub arrange: Option<ArrangeView>,
    /// What the effect asking me to choose cards does, while it asks.
    pub step: Option<StepLine>,
    /// That effect's step, when it picks two or more cards and the board draws every one of
    /// them, so they can be selected on it (ruling R39).
    pub many: Option<ManyPicks>,
    /// The DON!! I chose for the step I'm answering that the table doesn't show yet (an effect
    /// that rests, sets active or holds them does it when the step ends), one entry for each.
    pub don_chosen: Vec<DonSpot>,
    /// The cards on the table I chose for the step I'm answering that it applies when it ends,
    /// as `don_chosen` says for DON!!. Only cards both players see on the table.
    pub cards_chosen: Vec<Uid>,
    /// The pop-up window, while I decide one of its moments (ruling R58). In a replay with Show
    /// everything on it also holds the bot's Search, TrashPick or Pick (ruling R67). The tray,
    /// the put-back row and the card resolving stay as they are: the window is another way to
    /// show them.
    pub popup: Option<PopUp>,
    pub hidden: Option<Hidden>,
}

impl SideBoard {
    /// Every box this side draws: Leader, Characters, Stage, hand, face-up Life and trash.
    pub fn boxes(&self) -> impl Iterator<Item = &CardBox> {
        std::iter::once(&self.leader)
            .chain(&self.characters)
            .chain(&self.stage)
            .chain(&self.hand)
            .chain(&self.life_face_up)
            .chain(&self.trash)
    }
}

impl Board {
    /// Every box the board draws: both sides' boxes, then the tray, the card resolving, the cards
    /// being put back and the window's source and cards.
    pub fn boxes(&self) -> impl Iterator<Item = &CardBox> {
        self.me
            .boxes()
            .chain(self.opp.boxes())
            .chain(self.tray.iter().flat_map(|t| &t.cards))
            .chain(&self.resolving)
            .chain(self.arrange.iter().flat_map(|a| &a.cards))
            .chain(
                self.popup
                    .iter()
                    .flat_map(|p| p.source.iter().chain(&p.cards)),
            )
    }

    /// The box that carries `uid`, if the board draws one.
    pub fn find(&self, uid: Uid) -> Option<&CardBox> {
        self.boxes().find(|b| b.uid == Some(uid))
    }
}

fn phase_words(phase: Phase) -> &'static str {
    match phase {
        Phase::Mulligan => "Keep or redraw",
        Phase::Main => "Main phase",
        Phase::AttackTarget => "Choosing an attack target",
        Phase::BeforeBlocker => "Before blocks",
        Phase::Blocker => "Block step",
        Phase::Counter => "Counter step",
        Phase::LifeTrigger => "Life [Trigger] check",
        Phase::DeploySwap => "Field is full: trash a Character",
        Phase::EndTurnEqualDon | Phase::EndingTurn => "End of turn",
        Phase::GameOver => "Game over",
    }
}

/// Builds boxes from one game, for one seat's list of actionable uids.
pub(crate) struct Boxes<'a> {
    game: &'a Game,
    db: &'a CardDb,
    actionable: BTreeSet<Uid>,
}

impl<'a> Boxes<'a> {
    /// Boxes for `game`, with the cards `options` name marked actionable.
    pub(crate) fn new(game: &'a Game, options: &[OptionView]) -> Self {
        Boxes {
            game,
            db: game.db(),
            actionable: options.iter().filter_map(|o| o.card).collect(),
        }
    }

    /// A card the engine named no uid for: printed numbers only.
    pub(crate) fn printed(&self, card: CardIdx) -> CardBox {
        let def = self.db.def(card);
        CardBox {
            uid: None,
            card,
            name: def.name.clone(),
            kind: def.kind,
            cost: def.cost,
            power: def.power,
            counter: def.counter,
            don: 0,
            rested: false,
            sick: false,
            silenced: false,
            cant_attack: false,
            cant_rest: false,
            blocker: false,
            rush: false,
            actionable: false,
        }
    }

    fn printed_all(&self, cards: &[CardIdx]) -> Vec<CardBox> {
        cards.iter().map(|&c| self.printed(c)).collect()
    }

    /// A card the view shows: its numbers come from the view. `counter` is the value in hand.
    fn viewed(&self, v: &CardView, counter: Option<i32>) -> CardBox {
        CardBox {
            uid: Some(v.uid),
            power: v.power,
            cost: v.cost,
            counter: counter.unwrap_or_else(|| self.db.def(v.card).counter),
            don: v.don,
            rested: v.rested,
            sick: v.sick,
            silenced: v.silenced,
            cant_attack: self.cant_attack(v.uid),
            cant_rest: self.cant_rest(v.uid),
            blocker: has_blocker(self.game, v.uid),
            rush: has_rush(self.game, v.uid),
            actionable: self.actionable.contains(&v.uid),
            ..self.printed(v.card)
        }
    }

    /// An effect stops `uid` attacking: only ever a Leader or Character on the field.
    fn cant_attack(&self, uid: Uid) -> bool {
        let owner = self.game.card(uid).owner;
        let on_field = [ZoneKind::Leader, ZoneKind::Characters]
            .into_iter()
            .any(|z| self.game.zone(owner, z).iter().any(|&(u, _)| u == uid));
        on_field && self.game.cant_attack(uid)
    }

    /// An effect stops `uid` being rested: only ever a Character on the field.
    fn cant_rest(&self, uid: Uid) -> bool {
        let owner = self.game.card(uid).owner;
        self.game.zone(owner, ZoneKind::Characters).iter().any(|&(u, _)| u == uid) && self.game.cant_rest(uid)
    }

    fn field(&self, cards: &[CardView]) -> Vec<CardBox> {
        cards.iter().map(|v| self.viewed(v, None)).collect()
    }

    /// A card named by uid: one the seat's options name, the look list or the resolving effect.
    pub(crate) fn by_uid(&self, uid: Uid) -> CardBox {
        let g = self.game;
        CardBox {
            uid: Some(uid),
            power: g.power(uid),
            cost: g.cost(uid),
            silenced: g.card(uid).silenced,
            cant_attack: self.cant_attack(uid),
            cant_rest: self.cant_rest(uid),
            blocker: has_blocker(g, uid),
            actionable: self.actionable.contains(&uid),
            ..self.printed(g.card(uid).card)
        }
    }

    /// A card of `game`'s own zone, for show-everything.
    fn open_card(&self, uid: Uid, card: CardIdx, in_hand: bool) -> CardBox {
        CardBox {
            uid: Some(uid),
            counter: if in_hand {
                self.game.hand_counter(uid)
            } else {
                self.db.def(card).counter
            },
            ..self.printed(card)
        }
    }

    fn zone(&self, seat: Seat, z: ZoneKind) -> Vec<CardBox> {
        self.game
            .zone(seat, z)
            .into_iter()
            .map(|(uid, card)| self.open_card(uid, card, z == ZoneKind::Hand))
            .collect()
    }

    fn side(&self, v: &SideView, hand: Vec<CardBox>) -> SideBoard {
        SideBoard {
            leader: self.viewed(&v.leader, None),
            characters: self.field(&v.characters),
            stage: self.field(&v.stage),
            hand,
            hand_count: v.hand_count,
            life_count: v.life_count,
            life_face_up: self.printed_all(&v.life_face_up),
            life_face_up_at: v.life_face_up_at.clone(),
            deck_count: v.deck_count,
            trash: self.printed_all(&v.trash),
            don_active: v.don_active,
            don_rested: v.don_rested,
            don_held_active: v.don_held_active,
            don_held_rested: v.don_held_rested,
            don_deck: v.don_deck,
            don_picks: Vec::new(),
        }
    }
}

fn battle(game: &Game, boxes: &Boxes, view: &SeatView) -> Option<Battle> {
    let attacker = game.attacker().filter(|_| !game.battle_over())?;
    let defender = game.defender();
    let show = |uid: Uid| format!("{} ({})", boxes.by_uid(uid).name, game.power(uid));
    let mut text = match defender {
        Some(d) => format!("{} is attacking {}", show(attacker), show(d)),
        None => format!("{} is choosing a target", boxes.by_uid(attacker).name),
    };
    if view.counter_amount > 0 {
        text.push_str(&format!(" · counters +{}", view.counter_amount));
    }
    Some(Battle {
        attacker,
        defender,
        text,
    })
}

/// Whether `me` may know which card `uid` is: its identity is known to them, or it lies in an
/// open area.
fn knows(game: &Game, me: Seat, uid: Uid) -> bool {
    let owner = game.card(uid).owner;
    game.card(uid).known[me.index()].identity
        || ZoneKind::ALL
            .into_iter()
            .filter(|z| z.is_open())
            .any(|z| game.zone(owner, z).iter().any(|&(u, _)| u == uid))
}

/// The tray's title when it holds the cards my options name that nothing else shows.
pub(crate) const TRAY_CHOOSE: &str = "Cards to choose from";

/// The tray's title when it holds the cards I look at.
const TRAY_LOOK: &str = "Cards you're looking at";

/// The tray's title when it holds cards the other player looks at that I know are there: the ones
/// they revealed.
const TRAY_SHOWN: &str = "Cards shown to you";

/// The tray's title and its cards when it isn't the Life card: the cards the effect lets me look
/// at, else the cards my options name that nothing else on the table shows. A card `me` can't
/// identify stays off the tray (its option button still carries the engine's label).
fn tray_uids(
    game: &Game,
    me: Seat,
    options: &[OptionView],
    on_table: &[Uid],
) -> Option<(&'static str, Vec<Uid>)> {
    let look = game.shown_to(me);
    if !look.is_empty() {
        let title = if game.looker() == Some(me) {
            TRAY_LOOK
        } else {
            TRAY_SHOWN
        };
        return Some((title, look));
    }
    let mut named: Vec<Uid> = Vec::new();
    for uid in options.iter().filter_map(|o| o.card) {
        if !on_table.contains(&uid) && !named.contains(&uid) && knows(game, me, uid) {
            named.push(uid);
        }
    }
    (!named.is_empty()).then_some((TRAY_CHOOSE, named))
}

/// The tray holds the first of: the Life card being checked, the cards the effect lets me look
/// at, the cards my options name that nothing else on the table shows.
fn tray(
    boxes: &Boxes,
    view: &SeatView,
    options: &[OptionView],
    me: Seat,
    on_table: &[Uid],
) -> Option<Tray> {
    if let Some(card) = view.trigger {
        let title = if boxes.game.trigger_chance().is_some() {
            // After effect damage the card is in the hand by then (review M6).
            "Life card now in your hand: use its [Trigger]?"
        } else if boxes.game.trigger_question().is_some() {
            "Life card: use its [Trigger]?"
        } else {
            "Life card: [Trigger] resolving"
        };
        return Some(Tray {
            title: title.to_owned(),
            cards: vec![boxes.printed(card)],
        });
    }
    let (title, uids) = tray_uids(boxes.game, me, options, on_table)?;
    Some(Tray {
        title: title.to_owned(),
        cards: uids.into_iter().map(|u| boxes.by_uid(u)).collect(),
    })
}

/// `me`'s put-back while `me` decides it. The cards go to the bottom when the engine places each
/// one there, or when they already sit together at the bottom of the deck (Characters an
/// opponent's effect put there, which the owner orders in place).
fn arrange(game: &Game, boxes: &Boxes, me: Seat) -> Option<ArrangeView> {
    let (left, to_bottom) = game.arranging(me)?;
    let deck = game.zone(me, ZoneKind::Deck);
    let at_bottom = deck.len() >= left.len()
        && deck[deck.len() - left.len()..]
            .iter()
            .all(|(uid, _)| left.contains(uid));
    Some(ArrangeView {
        cards: left.into_iter().map(|u| boxes.by_uid(u)).collect(),
        to_bottom: to_bottom || at_bottom,
    })
}

/// What `me` sees. With `show_all` off it reads only `me`'s view and options, the cards `me`
/// is looking at, the battle in the open, and the numbers of cards those name. With it on, the
/// bot's hand and both decks and Life lists are listed too.
pub fn build_board(game: &Game, me: Seat, show_all: bool) -> Board {
    build_board_as(game, me, me, show_all)
}

/// `build_board` for `me`'s view, with the words of any window chosen for `viewer`: every "your"
/// in them is `viewer`'s. The bot's window in a replay is `me` = the bot, `viewer` = Zach.
pub(crate) fn build_board_as(game: &Game, me: Seat, viewer: Seat, show_all: bool) -> Board {
    let view = game.view(me);
    let options = my_options(game, me);
    let boxes = Boxes::new(game, &options);
    let my_hand = view
        .my_hand
        .iter()
        .map(|v| boxes.viewed(v, Some(game.hand_counter(v.uid))))
        .collect();
    let opp_hand = if show_all {
        boxes.zone(me.other(), ZoneKind::Hand)
    } else {
        view.opp_known_hand
            .iter()
            .flat_map(|(&card, &n)| std::iter::repeat_n(card, usize::from(n)))
            .map(|card| boxes.printed(card))
            .collect()
    };
    let (mut me_side, mut opp_side) = (
        boxes.side(&view.me, my_hand),
        boxes.side(&view.opp, opp_hand),
    );
    for o in &options {
        if let Action::PickDon(spot) = o.action {
            let seat = match spot {
                DonSpot::Active { seat, .. } | DonSpot::Rested { seat, .. } => seat,
                DonSpot::Given(uid) => game.card(uid).owner,
            };
            let side = if seat == me { &mut me_side } else { &mut opp_side };
            side.don_picks.push(DonPick { spot, index: o.index, label: o.label.clone() });
        }
    }
    let on_table: Vec<Uid> = me_side
        .boxes()
        .chain(opp_side.boxes())
        .filter_map(|b| b.uid)
        .collect();

    let my_decision = game.outcome().is_none() && game.decision().actor == me;
    let status = format!(
        "Turn {} · {} · {} · {}",
        view.turn,
        if view.my_turn {
            "Your turn"
        } else {
            "The AI's turn"
        },
        phase_words(view.phase),
        if game.outcome().is_some() {
            "Game over"
        } else if my_decision {
            "You decide"
        } else {
            "The AI decides"
        },
    );
    let arrange = arrange(game, &boxes, me);
    // The put-back row shows the cards being put back, so the tray doesn't.
    let tray = match arrange {
        Some(_) => None,
        None => tray(&boxes, &view, &options, me, &on_table),
    };
    let many = many_picks(game, me);
    let popup = popup(
        game,
        &boxes,
        &Seen {
            me,
            viewer,
            my_decision,
            trigger: view.trigger,
            options: &options,
            arrange: arrange.as_ref(),
            tray: tray.as_ref(),
            many: many.as_ref(),
        },
    );
    let mut board = Board {
        turn: view.turn,
        my_turn: view.my_turn,
        phase: view.phase,
        my_decision,
        status,
        battle: battle(game, &boxes, &view),
        tray,
        resolving: game.resolving_for(me).map(|u| boxes.by_uid(u)),
        arrange,
        step: step_line(game, me),
        many: None,
        don_chosen: game.effect_step(me).map(|s| s.chosen_dons).unwrap_or_default(),
        cards_chosen: game
            .effect_step(me)
            .map(|s| s.chosen_cards)
            .unwrap_or_default()
            .into_iter()
            .filter(|u| {
                [&me_side, &opp_side].into_iter().any(|side| {
                    std::iter::once(&side.leader)
                        .chain(&side.characters)
                        .chain(&side.stage)
                        .any(|b| b.uid == Some(*u))
                })
            })
            .collect(),
        popup,
        hidden: show_all.then(|| Hidden {
            my_deck: boxes.zone(me, ZoneKind::Deck),
            my_life: boxes.zone(me, ZoneKind::Life),
            opp_deck: boxes.zone(me.other(), ZoneKind::Deck),
            opp_life: boxes.zone(me.other(), ZoneKind::Life),
        }),
        me: me_side,
        opp: opp_side,
    };
    board.many = many.filter(|m| m.cards.iter().all(|&u| board.find(u).is_some()));
    board
}
