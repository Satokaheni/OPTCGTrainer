//! The deck builder without a window, laid out by Bevy's own UI layout. Its buttons are found by
//! their labels and clicked by triggering `Activate`, as the button widget does, and its cards are
//! clicked the same way. The card set is 1.45b by name, so a longer tested list in a newer set
//! changes none of this.

mod common;

use std::path::{Path, PathBuf};

use bevy::input::keyboard::{Key, KeyCode, KeyboardInput};
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::{Activate, Button};
use common::*;
use optcg_app::{
    CardGrid, Catalog, Ctx, DeckCommand, DeckDialog, DeckDraft, DeckFolders, DeckPlugin, DeckReader, DeckRowCard, EmptyNote,
    Filters, FilterButton, FindBox, GridCard, GridRow, GridView, Library, ListPad, Marked, MarkedCard, NameBox, Printed, ProblemChip,
    Ribbon, Screen, SearchBox, Seeds, StartPlugin, StepButton, Steppers, ThumbCard, catalog, columns, is_card, leader_line,
    plain, problem_cards, totals, unplayable, works,
};
use optcg_cards::{CardDb, CardIdx, CardKind, DeckFormat, DeckList, banned, fits_leader, idle_under, problems};

const BLACKBEARD: &str = "1xOP09-081\n4xOP09-089\n4xOP09-095\n4xOP11-083\n2xOP17-095\n4xEB05-046\n4xOP09-086\n\
4xOP18-080\n1xPRB02-015\n1xOP09-084\n4xOP10-082\n3xST27-003\n3xOP09-093\n4xOP09-096\n1xOP09-097\n3xOP09-098\n\
4xOP09-099\n";
const TEACH: &str = "OP09-081";
const STRONGER: &str = "OP09-089";
const MR3: &str = "OP09-056";
const MORIA: &str = "OP06-086";

fn printed() -> &'static Printed {
    static PRINTED: std::sync::OnceLock<Printed> = std::sync::OnceLock::new();
    PRINTED.get_or_init(|| Printed::load(&optcg_cards::repo_path("")))
}

/// What the list offers `leader` in `format`, as the screen asks for it.
fn catalog_for(db: &CardDb, leader: Option<CardIdx>, format: DeckFormat, filters: &Filters) -> Catalog {
    catalog(&Ctx::new(db, printed()), leader, format, filters)
}

/// The filters a screen starts with for the Leader.
fn base(db: &CardDb, leader: CardIdx) -> Filters {
    Filters::base(Some(db.def(leader)))
}

fn standard_unbanned(db: &CardDb, c: CardIdx) -> bool {
    !banned(db.def(c), DeckFormat::Standard, db)
}

struct Fixture {
    app: App,
    root: PathBuf,
    sim: PathBuf,
    _dirs: [TempDir; 3],
}

/// Present in the test app: its text boxes never reach the Mac's clipboard. A box's Copy, Cut and
/// Paste are taken out of its queue before bevy applies them, so no ordinary test reads or writes
/// the real clipboard (bevy's box is the only reader there is). The ignored test of the real
/// clipboard takes this resource away.
#[derive(Resource)]
struct BoxesStayOffTheClipboard;

fn keep_boxes_off_the_clipboard(mut boxes: Query<&mut EditableText>, guard: Option<Res<BoxesStayOffTheClipboard>>) {
    if guard.is_none() {
        return;
    }
    for mut text in &mut boxes {
        if text.pending_edits.iter().any(|e| matches!(e, bevy::text::TextEdit::Copy | bevy::text::TextEdit::Cut | bevy::text::TextEdit::Paste)) {
            text.pending_edits.retain(|e| !matches!(e, bevy::text::TextEdit::Copy | bevy::text::TextEdit::Cut | bevy::text::TextEdit::Paste));
        }
        assert!(text.pending_paste.is_none(), "no paste is waiting on the clipboard");
    }
}

fn fixture(size: UVec2, start_screen: bool) -> Fixture {
    let play = TempDir::new("deck-play");
    let root = TempDir::new("deck-root");
    let sim = TempDir::new("deck-sim");
    let decks = root.0.join("decks");
    std::fs::create_dir_all(&decks).expect("decks folder");
    for entry in std::fs::read_dir(optcg_cards::repo_path("decks")).expect("the training decks") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "txt") {
            std::fs::copy(&path, decks.join(path.file_name().expect("a name"))).expect("copied");
        }
    }
    std::fs::write(sim.0.join("BB.txt"), BLACKBEARD).expect("sim deck");
    std::fs::write(sim.0.join("Buggy.txt"), "1xOP09-042\n4xOP09-056\n").expect("sim deck");
    let mut app = layout_app_sized(&play.0, size);
    {
        let mut library = app.world_mut().resource_mut::<Library>();
        library.db = library.sets.named("1.45b").expect("the set 1.45b loads");
        library.decks = optcg_play::decks::deck_choices(&decks, &library.db);
    }
    app.add_plugins((bevy::ui_widgets::TextInputPlugin, bevy::input_focus::InputDispatchPlugin));
    app.world_mut().spawn((bevy::window::Window::default(), bevy::window::PrimaryWindow));
    app.add_systems(PostUpdate, keep_boxes_off_the_clipboard.before(bevy::text::EditableTextSystems));
    app.insert_resource(DeckFolders { root: root.0.clone(), sim: Some(sim.0.clone()) })
        .insert_resource(BoxesStayOffTheClipboard)
        .insert_resource(ListPad::default())
        .insert_resource(InputFocus::default());
    if start_screen {
        app.add_plugins(StartPlugin).insert_resource(Seeds { first: Some(1) });
    } else {
        app.world_mut().resource_mut::<NextState<Screen>>().set(Screen::Decks);
    }
    app.add_plugins(DeckPlugin);
    updates(&mut app, 4);
    let (root_path, sim_path) = (root.0.clone(), sim.0.clone());
    Fixture { app, root: root_path, sim: sim_path, _dirs: [play, root, sim] }
}

fn small() -> UVec2 {
    UVec2::new(1280, 800)
}

fn db(app: &App) -> std::sync::Arc<CardDb> {
    app.world().resource::<Library>().db.clone()
}

fn texts(app: &mut App) -> Vec<String> {
    let mut query = app.world_mut().query::<&Text>();
    query.iter(app.world()).map(|t| t.0.clone()).collect()
}

fn has(app: &mut App, words: &str) -> bool {
    texts(app).iter().any(|t| t == words)
}

fn button(app: &mut App, label: &str) -> Option<Entity> {
    let mut buttons = app.world_mut().query_filtered::<(Entity, &Children), With<Button>>();
    let buttons: Vec<(Entity, Vec<Entity>)> =
        buttons.iter(app.world()).map(|(e, children)| (e, children.to_vec())).collect();
    buttons.into_iter().find_map(|(entity, children)| {
        children.iter().any(|&c| app.world().get::<Text>(c).is_some_and(|t| t.0 == label)).then_some(entity)
    })
}

fn click(app: &mut App, label: &str) {
    let entity = button(app, label).unwrap_or_else(|| panic!("a `{label}` button; the texts are {:?}", texts(app)));
    app.world_mut().trigger(Activate { entity });
    updates(app, 3);
}

fn cmd(app: &mut App, command: DeckCommand) {
    app.world_mut().write_message(command);
    updates(app, 3);
}

fn draft(app: &App) -> DeckDraft {
    app.world().resource::<DeckDraft>().clone()
}

fn clipboard(app: &mut App, text: &str) {
    app.world_mut().resource_mut::<ListPad>().0 = Some(text.to_owned());
}

/// What Copy list put on the stand-in clipboard.
fn on_the_pad(app: &mut App) -> String {
    app.world().resource::<ListPad>().0.clone().expect("a list was copied")
}

fn card(app: &App, id: &str) -> CardIdx {
    db(app).idx(id).unwrap_or_else(|| panic!("{id} is in the card list"))
}

fn open_with(app: &mut App, list: &str) {
    cmd(app, DeckCommand::Open(None));
    clipboard(app, list);
    cmd(app, DeckCommand::Paste);
    updates(app, 4);
}

fn blackbeard(app: &mut App) {
    open_with(app, BLACKBEARD);
}

fn search(app: &mut App, text: &str) {
    let mut q = app.world_mut().query_filtered::<&mut EditableText, With<SearchBox>>();
    q.single_mut(app.world_mut()).expect("the search box").editor_mut().set_text(text);
    updates(app, 6);
}

fn grid_cards(app: &mut App) -> Vec<(Entity, CardIdx)> {
    let mut q = app.world_mut().query::<(Entity, &GridCard)>();
    q.iter(app.world()).map(|(e, c)| (e, c.0)).collect()
}

fn grid_card(app: &mut App, card: CardIdx) -> Option<Entity> {
    grid_cards(app).into_iter().find(|(_, c)| *c == card).map(|(e, _)| e)
}

fn deck_cards(app: &mut App) -> Vec<(Entity, CardIdx)> {
    let mut q = app.world_mut().query::<(Entity, &DeckRowCard)>();
    q.iter(app.world()).map(|(e, c)| (e, c.0)).collect()
}

fn click_entity(app: &mut App, entity: Entity) {
    app.world_mut().trigger(Activate { entity });
    updates(app, 3);
}

fn right_click(app: &mut App, entity: Entity) {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerClick};
    use bevy::picking::pointer::{Location, PointerButton, PointerId};
    let location =
        Location { target: NormalizedRenderTarget::None { width: 1280, height: 800 }, position: Vec2::ZERO };
    app.world_mut().trigger(PointerClick {
        entity,
        pointer: Pointer::new(PointerId::Mouse, location),
        button: PointerButton::Secondary,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
        duration: std::time::Duration::from_millis(80),
        count: 1,
    });
    updates(app, 3);
}

fn descendants(app: &App, root: Entity) -> Vec<Entity> {
    let mut out = Vec::new();
    let mut stack = vec![root];
    while let Some(e) = stack.pop() {
        if let Some(children) = app.world().get::<Children>(e) {
            for &c in children {
                out.push(c);
                stack.push(c);
            }
        }
    }
    out
}

fn words_under(app: &App, root: Entity) -> Vec<String> {
    descendants(app, root).into_iter().filter_map(|e| app.world().get::<Text>(e).map(|t| t.0.clone())).collect()
}

fn ribbons_under(app: &App, root: Entity) -> Vec<(Ribbon, Rect)> {
    descendants(app, root)
        .into_iter()
        .filter_map(|e| app.world().get::<Ribbon>(e).map(|r| (*r, rect(app, e))))
        .collect()
}

fn key_event(app: &mut App, key: KeyCode, state: bevy::input::ButtonState) {
    app.world_mut().write_message(KeyboardInput {
        key_code: key,
        logical_key: Key::Escape,
        state,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    updates(app, 3);
}

/// A press and a release of Esc, as the window reports them.
fn press(app: &mut App, key: KeyCode) {
    key_event(app, key, bevy::input::ButtonState::Pressed);
    key_event(app, key, bevy::input::ButtonState::Released);
}

fn focus(app: &App) -> Option<Entity> {
    app.world().resource::<InputFocus>().get()
}

fn one_of<C: Component>(app: &mut App) -> Entity {
    one::<C>(app)
}

fn count_of(list: &DeckList, id: &str) -> u8 {
    list.cards.iter().find(|(c, _)| c == id).map_or(0, |(_, n)| *n)
}

fn texts_with(app: &mut App, start: &str) -> Vec<String> {
    texts(app).into_iter().filter(|t| t.starts_with(start)).collect()
}

#[test]
fn the_decks_button_lists_every_deck_and_the_sims_own() {
    let mut fx = fixture(small(), true);
    let list = DeckList::read(BLACKBEARD).0;
    optcg_play::decks::save_deck(&fx.root, "Mine One", &list, false).expect("a deck of mine");
    let app = &mut fx.app;
    let sim_before: Vec<(String, Vec<u8>)> = ["BB.txt", "Buggy.txt"]
        .iter()
        .map(|n| ((*n).to_owned(), std::fs::read(fx.sim.join(n)).expect("sim deck")))
        .collect();
    click(app, "Deck Builder");
    assert_eq!(screen(app), Screen::Decks);
    let shown = texts(app);
    for name in ["Mine One", "rocks", "buggy_user", "luffy_rg", "robin_gy", "BB", "Buggy"] {
        assert!(button(app, name).is_some(), "{name} is listed: {shown:?}");
    }
    let copies = shown.iter().filter(|t| *t == "Opens as a copy").count();
    assert_eq!(copies, 6, "the four training decks and the two of the sim open as copies, mine doesn't");
    click(app, "BB");
    assert_eq!(texts_with(app, "50/50").len(), 1, "the sim's deck opens: {:?}", texts(app));
    assert_eq!(draft(app).name, "BB");
    let after: Vec<(String, Vec<u8>)> = ["BB.txt", "Buggy.txt"]
        .iter()
        .map(|n| ((*n).to_owned(), std::fs::read(fx.sim.join(n)).expect("sim deck")))
        .collect();
    assert_eq!(sim_before, after, "the sim's own folder is only read");
    assert_eq!(std::fs::read_dir(&fx.sim).expect("sim folder").count(), 2, "nothing was added to it");
}

#[test]
fn a_missing_sim_folder_is_no_error() {
    let mut fx = fixture(small(), true);
    fx.app.world_mut().resource_mut::<DeckFolders>().sim = Some(fx.root.join("no such folder"));
    click(&mut fx.app, "Deck Builder");
    assert_eq!(screen(&fx.app), Screen::Decks);
    assert!(button(&mut fx.app, "rocks").is_some());
    assert!(button(&mut fx.app, "BB").is_none());
    fx.app.world_mut().resource_mut::<DeckFolders>().sim = None;
    click(&mut fx.app, "Back");
    click(&mut fx.app, "Deck Builder");
    assert!(button(&mut fx.app, "rocks").is_some());
}

#[test]
fn a_screen_with_nothing_in_it_says_what_to_do_first() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    assert!(
        texts_with(app, "You haven't saved a deck yet").len() == 1,
        "the list says what to do: {:?}",
        texts(app)
    );
    click(app, "New deck");
    assert_eq!(texts_with(app, "No Leader yet").len(), 1, "one line says what to do, not three: {:?}", texts(app));
}

#[test]
fn a_new_deck_asks_for_a_leader_first() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    assert!(has(app, "0/50 Pick a Leader"), "{:?}", texts(app));
    let db = db(app);
    let shown = app.world().resource::<GridView>().shown.clone();
    assert!(!shown.is_empty());
    assert!(shown.iter().all(|&c| db.def(c).kind == CardKind::Leader && is_card(db.def(c))), "Leaders only");
    let mut seen_broken = false;
    for &c in &shown {
        let works = works(db.def(c));
        assert!(!(works && seen_broken), "working Leaders come first");
        seen_broken |= !works;
    }
    assert!(has(app, "Type (1)"), "Type is Leader, in plain sight: {:?}", texts(app));
    assert!(button(app, "5").is_none(), "no panel is open");
    let first = shown[0];
    let entity = grid_card(app, first).expect("the first Leader is drawn");
    click_entity(app, entity);
    assert_eq!(draft(app).list.leader.as_deref(), Some(db.def(first).id.as_str()));
    let leader = db.def(first);
    let shown = app.world().resource::<GridView>().shown.clone();
    assert!(!shown.is_empty());
    assert!(
        shown.iter().all(|&c| fits_leader(leader, db.def(c), DeckFormat::Standard, &db)),
        "only cards this Leader can use"
    );
    assert!(has(app, "Type (3)") && has(app, "Color (1)"), "the filters are set for the Leader: {:?}", texts(app));
    assert!(texts_with(app, "No Leader yet").is_empty());
    assert!(texts_with(app, "Leader: ").len() == 1, "{:?}", texts(app));
}

#[test]
fn a_click_adds_and_a_click_in_the_deck_removes() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    let (teach, stronger) = (card(app, TEACH), card(app, STRONGER));
    cmd(app, DeckCommand::SetLeader(teach));
    search(app, STRONGER);
    let entity = grid_card(app, stronger).expect("Stronger is in the list");
    click_entity(app, entity);
    assert_eq!(count_of(&draft(app).list, STRONGER), 1);
    let entity = grid_card(app, stronger).expect("still there");
    click_entity(app, entity);
    assert_eq!(count_of(&draft(app).list, STRONGER), 2);
    let in_deck = deck_cards(app);
    assert_eq!(in_deck.len(), 1, "one card in the deck's rows");
    click_entity(app, in_deck[0].0);
    assert_eq!(count_of(&draft(app).list, STRONGER), 1);
    let in_deck = deck_cards(app);
    click_entity(app, in_deck[0].0);
    assert_eq!(count_of(&draft(app).list, STRONGER), 0);
    assert!(draft(app).list.cards.is_empty(), "the last copy takes the card out of the list");

    let entity = grid_card(app, stronger).expect("still there");
    right_click(app, entity);
    let reader = one_of::<DeckReader>(app);
    assert_eq!(app.world().get::<DeckReader>(reader).expect("the reader").0, stronger);
    assert!(draft(app).list.cards.is_empty(), "a right click adds nothing");
    cmd(app, DeckCommand::Add(stronger));
    cmd(app, DeckCommand::Close);
    let entity = deck_cards(app)[0].0;
    right_click(app, entity);
    assert!(app.world_mut().query::<&DeckReader>().iter(app.world()).count() == 1, "a right click in the deck reads too");
    assert_eq!(count_of(&draft(app).list, STRONGER), 1, "and removes nothing");
}

#[test]
fn the_badge_names_each_problem_as_the_deck_changes() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    open_with(app, &BLACKBEARD.replace("4xOP09-089", "5xOP09-089"));
    let db = db(app);
    let (stronger, mr3) = (card(app, STRONGER), card(app, MR3));
    let name = &db.def(stronger).name;
    let five = format!("5 copies of {name} ({STRONGER})");
    assert!(has(app, "51/50 2 problems"), "{:?}", texts(app));
    assert!(button(app, "51 of 50 cards").is_some());
    assert!(button(app, &five).is_some(), "{five}: {:?}", texts(app));
    cmd(app, DeckCommand::Remove(stronger));
    assert!(has(app, "50/50 Legal"), "a pasted list may go past the limit, and the badge says so: {:?}", texts(app));
    assert!(button(app, &five).is_none(), "the problem goes with its cause");
    cmd(app, DeckCommand::Remove(stronger));
    cmd(app, DeckCommand::Add(mr3));
    let found = problems(&draft(app).list, &db);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].ends_with(&format!("({MR3}) isn't black")), "{found:?}");
    assert!(has(app, "50/50 1 problem"), "{:?}", texts(app));
    assert!(button(app, &found[0]).is_some());
}

#[test]
fn switching_to_unlimited_drops_the_bans() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    let db = db(app);
    let moria = card(app, MORIA);
    cmd(app, DeckCommand::Add(moria));
    let banned = format!("{} ({MORIA}) is banned in Standard", db.def(moria).name);
    assert!(button(app, &banned).is_some(), "{banned}: {:?}", texts(app));
    click(app, "Standard");
    click(app, "Unlimited");
    assert_eq!(draft(app).list.format, DeckFormat::Unlimited);
    assert!(button(app, &banned).is_none(), "Unlimited has no bans: {:?}", texts(app));
    assert!(button(app, "51 of 50 cards").is_some(), "the size rule stays");
    cmd(app, DeckCommand::Remove(moria));
    assert!(has(app, "50/50 Legal"));
    click(app, "Unlimited");
    click(app, "Standard");
    assert_eq!(draft(app).list.format, DeckFormat::Standard);
}

#[test]
fn a_card_that_doesnt_work_yet_is_dimmed_and_can_be_added() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    let db = db(app);
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    let fits: Vec<CardIdx> = catalog_for(&db, Some(teach), DeckFormat::Standard, &base(&db, teach)).shown;
    let broken = *fits.iter().find(|&&c| !works(db.def(c))).expect("a card that doesn't work");
    let fine = *fits.iter().find(|&&c| works(db.def(c))).expect("a card that works");
    search(app, &db.def(fine).id);
    let entity = grid_card(app, fine).expect("the working card is drawn");
    assert!(ribbons_under(app, entity).iter().all(|(r, _)| *r != Ribbon::NotWorking));
    assert!(!words_under(app, entity).contains(&"Not working yet".to_owned()));
    search(app, &db.def(broken).id);
    let entity = grid_card(app, broken).expect("the broken card is drawn");
    assert!(words_under(app, entity).contains(&"Not working yet".to_owned()), "{:?}", words_under(app, entity));
    let ribbon = ribbons_under(app, entity).into_iter().find(|(r, _)| *r == Ribbon::NotWorking).expect("a ribbon").1;
    let card_box = rect(app, descendants(app, entity)[0]);
    assert!((ribbon.max.y - card_box.max.y).abs() <= 1.0, "the ribbon is at the foot of the card");
    assert!(ribbon.height() <= 20.0, "one line: {}", ribbon.height());
    assert!((ribbon.width() - card_box.width()).abs() <= 1.0);
    let dim = descendants(app, entity)
        .into_iter()
        .filter_map(|e| app.world().get::<BackgroundColor>(e))
        .map(|b| b.0.to_srgba())
        .find(|c| c.alpha > 0.0 && c.alpha < 0.5)
        .expect("a light dimming over the art");
    assert!(dim.red < 0.2 && dim.alpha < 0.4, "a little darker, not grey-black: {dim:?}");
    click_entity(app, entity);
    assert_eq!(count_of(&draft(app).list, &db.def(broken).id), 1, "it can be added");
    let in_deck = deck_cards(app)[0].0;
    assert!(
        ribbons_under(app, in_deck).iter().any(|(r, _)| *r == Ribbon::NotWorking),
        "the deck rows mark it too"
    );
}

#[test]
fn an_idle_card_carries_its_note() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    let db = db(app);
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    let fits = catalog_for(&db, Some(teach), DeckFormat::Standard, &base(&db, teach)).shown;
    let leader = db.def(teach);
    let idle: Vec<CardIdx> = fits.iter().copied().filter(|&c| idle_under(leader, db.def(c))).collect();
    assert!(!idle.is_empty(), "some card does nothing under this Leader");
    let both = idle.iter().copied().find(|&c| !works(db.def(c)));
    let only_idle = idle.iter().copied().find(|&c| works(db.def(c)));
    if let Some(only) = only_idle {
        search(app, &db.def(only).id);
        let entity = grid_card(app, only).expect("drawn");
        assert!(words_under(app, entity).contains(&"Does nothing with this Leader".to_owned()));
        assert!(!words_under(app, entity).contains(&"Not working yet".to_owned()));
    }
    let both = both.expect("a card that does nothing under this Leader and doesn't work yet");
    search(app, &db.def(both).id);
    let entity = grid_card(app, both).expect("drawn");
    let ribbons = ribbons_under(app, entity);
    let find = |kind| ribbons.iter().find(|(r, _)| *r == kind).map(|(_, r)| *r);
    let (idle_box, broken_box) = (find(Ribbon::Idle).expect("the idle note"), find(Ribbon::NotWorking).expect("and the other"));
    assert!(idle_box.max.y <= broken_box.min.y + 1.0, "the orange ribbon sits above the other");
    assert!(broken_box.height() <= 20.0);
    click_entity(app, entity);
    let in_deck = deck_cards(app)[0].0;
    assert!(
        ribbons_under(app, in_deck).iter().any(|(r, _)| *r == Ribbon::Idle),
        "the deck rows carry it too"
    );
}

#[test]
fn search_finds_by_name_number_and_type() {
    let fx = fixture(small(), false);
    let db = db(&fx.app);
    let ids = |text: &str| -> Vec<String> {
        let f = Filters { text: text.to_owned(), ..Filters::default() };
        let ctx = Ctx::new(&db, printed());
        (0..db.len())
            .map(|i| db.def(CardIdx(i as u16)))
            .filter(|d| is_card(d) && f.keeps(&ctx, d))
            .map(|d| d.id.clone())
            .collect()
    };
    let teach = db.def(card(&fx.app, TEACH));
    assert!(ids("BlackBeard").contains(&teach.id), "a type, in any case");
    assert!(ids("blackbeard").iter().any(|id| id == STRONGER), "a card of the type {{Blackbeard Pirates}}");
    assert!(ids(&teach.name.to_uppercase()).contains(&teach.id), "a name");
    for text in ["op09-08", "OP09 08", "op0908", "Op09.08"] {
        let found = ids(text);
        let wanted: Vec<String> = (0..=9)
            .map(|n| format!("OP09-08{n}"))
            .filter(|id| db.idx(id).is_some())
            .collect();
        assert!(!wanted.is_empty());
        for id in &wanted {
            assert!(found.contains(id), "{text} finds {id}");
        }
        assert!(found.iter().all(|id| id.starts_with("OP09-08")), "{text}: {found:?}");
    }
    assert_eq!(plain("OP09-08"), "op0908");
    assert_eq!(ids("zzzzzz"), Vec::<String>::new());
}

#[test]
fn search_and_filters_narrow_the_list_and_go_to_its_top() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    let db = db(app);
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    let all = catalog_for(&db, Some(teach), DeckFormat::Standard, &base(&db, teach)).shown;
    let shown = |app: &App| app.world().resource::<GridView>().shown.clone();
    assert_eq!(shown(app), all);
    click(app, "Cost");
    click(app, "4");
    let now = shown(app);
    assert!(!now.is_empty() && now.len() < all.len());
    assert!(now.iter().all(|&c| db.def(c).cost == 4));
    assert!(has(app, "Cost (1)"), "the button says how many choices are on: {:?}", texts(app));
    click(app, "4");
    assert_eq!(shown(app), all, "a second click takes the filter off");
    click(app, "Type (3)");
    click(app, "Character");
    click(app, "Stage");
    let now = shown(app);
    assert!(!now.is_empty() && now.iter().all(|&c| db.def(c).kind == CardKind::Event), "only Events are left");
    click(app, "Type (1)");
    click(app, "Counter");
    click(app, "+1000");
    assert!(shown(app).iter().all(|&c| db.def(c).kind == CardKind::Event && db.def(c).counter == 1000));
    click(app, "Counter (1)");
    click(app, "More");
    click(app, "Works already");
    let now = shown(app);
    assert!(now.iter().all(|&c| works(db.def(c))), "Works already keeps what the engine can play");
    click(app, "Works already");
    click(app, "More");
    cmd(app, DeckCommand::ClearFilters);
    click(app, "Set");
    click(app, "OP09");
    let now = shown(app);
    assert!(!now.is_empty() && now.iter().all(|&c| db.def(c).id.starts_with("OP09-")));
}

#[test]
fn the_screen_says_how_many_cards_work() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    let db = db(app);
    let real: Vec<CardIdx> =
        (0..db.len()).map(|i| CardIdx(i as u16)).filter(|&c| is_card(db.def(c))).collect();
    assert_eq!(real.len(), db.len() - 2, "DON!! and the empty entry aren't cards");
    let works_all = real.iter().filter(|&&c| works(db.def(c))).count();
    let grouped = |n: usize| {
        let s = n.to_string();
        let mut out = String::new();
        for (i, ch) in s.chars().enumerate() {
            if i > 0 && (s.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(ch);
        }
        out
    };
    let leaders: Vec<CardIdx> = real
        .iter()
        .copied()
        .filter(|&c| db.def(c).kind == CardKind::Leader && standard_unbanned(&db, c))
        .collect();
    let line = format!(
        "{} of {} cards work  \u{b7}  {} Leaders, {} work",
        grouped(works_all),
        grouped(real.len()),
        leaders.len(),
        leaders.iter().filter(|&&c| works(db.def(c))).count()
    );
    assert!(has(app, &line), "{line}: {:?}", texts_with(app, "1"));
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    let fit: Vec<CardIdx> = real
        .iter()
        .copied()
        .filter(|&c| fits_leader(db.def(teach), db.def(c), DeckFormat::Standard, &db) && standard_unbanned(&db, c))
        .collect();
    let line = format!(
        "{} of {} cards work  \u{b7}  {} fit this Leader, {} of them work",
        grouped(works_all),
        grouped(real.len()),
        fit.len(),
        fit.iter().filter(|&&c| works(db.def(c))).count()
    );
    assert!(has(app, &line), "{line}: {:?}", texts_with(app, "1"));
}

#[test]
fn the_counts_add_up() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    let db = db(app);
    let t = totals(&draft(app).list, &db);
    assert_eq!(t.kinds, [38, 8, 4], "Characters 38, Events 8, Stages 4");
    assert_eq!(t.cost, [0, 20, 3, 0, 16, 5, 3, 0, 0, 0, 3], "Cost 1:20 2:3 4:16 5:5 6:3 10:3");
    assert_eq!(t.counter, [21, 10, 19], "Counter +1000:21 +2000:10 none:19");
    for heading in ["Characters 38", "Events 8", "Stages 4"] {
        assert!(has(app, heading), "{heading}: {:?}", texts(app));
    }
    assert!(has(app, "Counter   +1000: 21    +2000: 10    none: 19"), "{:?}", texts_with(app, "Counter"));
    for (cost, n) in t.cost.iter().enumerate().filter(|(_, n)| **n > 0) {
        assert!(texts(app).contains(&n.to_string()), "the bar of cost {cost} says {n}");
    }
    let rows = deck_cards(app);
    assert_eq!(rows.len(), 16, "the 16 different cards besides the Leader");
    for kind in [CardKind::Character, CardKind::Event, CardKind::Stage] {
        let mut of: Vec<(f32, f32, i8)> = rows
            .iter()
            .filter(|(_, c)| db.def(*c).kind == kind)
            .map(|(e, c)| {
                let r = rect(app, *e);
                (r.min.y.round(), r.min.x, db.def(*c).cost)
            })
            .collect();
        of.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
        assert!(of.windows(2).all(|w| w[0].2 <= w[1].2), "{kind:?} rows go by cost: {of:?}");
    }
}

#[test]
fn a_legal_deck_that_has_cards_that_dont_work_says_it_cant_be_played_yet() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    let db = db(app);
    assert!(has(app, "50/50 Legal"));
    let bad = unplayable(&draft(app).list, &db);
    assert!(!bad.is_empty());
    let copies: u32 = bad.iter().map(|(_, n)| u32::from(*n)).sum();
    let lines = texts_with(app, "Can't be played yet: ");
    assert_eq!(lines.len(), 1, "{:?}", texts(app));
    assert!(lines[0].starts_with(&format!("Can't be played yet: {copies} cards don't work (")), "{}", lines[0]);
    assert!(lines[0].contains(&db.def(bad[0].0).name), "{}", lines[0]);
    assert!(lines[0].ends_with(')'));
    assert!(button(app, &lines[0]).is_none(), "it isn't a problem to click");

    // A legal deck whose every card works has nothing there. Its Leader has to work too.
    let usable = |leader: CardIdx| -> Vec<CardIdx> {
        catalog_for(&db, Some(leader), DeckFormat::Standard, &Filters::default())
            .shown
            .into_iter()
            .filter(|&c| works(db.def(c)) && !optcg_cards::banned(db.def(c), DeckFormat::Standard, &db))
            .collect()
    };
    let (teach, pool) = (0..db.len())
        .map(|i| CardIdx(i as u16))
        .filter(|&c| is_card(db.def(c)) && db.def(c).kind == CardKind::Leader && works(db.def(c)))
        .map(|l| (l, usable(l)))
        .find(|(_, pool)| pool.len() >= 14)
        .expect("a Leader that works, with 14 cards that work and fit it");
    let leader = db.def(teach);
    let mut list = DeckList { leader: Some(leader.id.clone()), ..DeckList::default() };
    let mut left = 50u8;
    for &c in &pool {
        let n = left.min(4);
        if n == 0 {
            break;
        }
        list.cards.push((db.def(c).id.clone(), n));
        left -= n;
    }
    assert_eq!(left, 0, "enough cards work to fill a deck");
    assert!(problems(&list, &db).is_empty(), "{:?}", problems(&list, &db));
    open_with(app, &list.copy_text());
    assert!(has(app, "50/50 Legal"), "{:?}", texts(app));
    assert!(texts_with(app, "Can't be played yet").is_empty(), "a deck that works has no line");
    let broken = *catalog_for(&db, Some(teach), DeckFormat::Standard, &Filters::default())
        .shown
        .iter()
        .find(|&&c| !works(db.def(c)) && !optcg_cards::banned(db.def(c), DeckFormat::Standard, &db))
        .expect("a card that doesn't work");
    let one_out = card(app, &list.cards[0].0);
    cmd(app, DeckCommand::Remove(one_out));
    cmd(app, DeckCommand::Add(broken));
    assert!(has(app, "50/50 Legal"), "{:?}", texts(app));
    assert_eq!(texts_with(app, "Can't be played yet: 1 card doesn't work (").len(), 1, "{:?}", texts(app));
}

#[test]
fn a_problem_points_at_its_card() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    let db = db(app);
    let mr3 = card(app, MR3);
    cmd(app, DeckCommand::Add(mr3));
    let problem = problems(&draft(app).list, &db)
        .into_iter()
        .find(|p| p.contains(&format!("({MR3})")))
        .expect("a problem about Mr. 3");
    assert_eq!(problem_cards(&problem, &draft(app).list), vec![MR3.to_owned()]);
    let marked = |app: &mut App| -> Vec<CardIdx> {
        let mut q = app.world_mut().query_filtered::<&DeckRowCard, With<MarkedCard>>();
        q.iter(app.world()).map(|c| c.0).collect()
    };
    assert!(marked(app).is_empty());
    click(app, &problem);
    assert_eq!(marked(app), vec![mr3], "a click marks the card");
    click(app, &problem);
    assert!(marked(app).is_empty(), "and a second click takes the mark off");
    let chip = app
        .world_mut()
        .query::<(Entity, &ProblemChip)>()
        .iter(app.world())
        .find(|(_, c)| c.cards == [MR3])
        .map(|(e, _)| e)
        .expect("the problem chip of Mr. 3");
    pickable(app);
    let at = rect(app, chip).center();
    let over = reaches(app, at, chip);
    let names: Vec<String> = under_mouse(app)
        .into_iter()
        .map(|e| {
            let comps: Vec<String> = app
                .world()
                .inspect_entity(e)
                .expect("entity")
                .map(|(_, c)| c.name().to_string().rsplit("::").next().unwrap_or("").to_owned())
                .collect();
            let parent = app.world().get::<ChildOf>(e).map(ChildOf::parent);
            format!("{e:?} parent {parent:?} chip {chip:?} {comps:?} rect {:?}", rect(app, e))
        })
        .collect();
    assert!(over, "the pointer is over the problem at {at}: {names:?}");
    updates(app, 3);
    assert_eq!(marked(app), vec![mr3], "so does the pointer over it");
    mouse(app, Vec2::new(5.0, 790.0), bevy::picking::pointer::PointerAction::Move { delta: Vec2::ZERO });
    updates(app, 3);
    assert!(marked(app).is_empty());
    assert!(app.world().resource::<Marked>().hover.is_empty());
}

#[test]
fn paste_and_copy_round_trip() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    let first = draft(app).list;
    assert_eq!(first.leader.as_deref(), Some(TEACH));
    assert_eq!(first.cards.len(), 16);
    cmd(app, DeckCommand::Copy);
    let copied = on_the_pad(app);
    assert_eq!(copied, first.copy_text());
    assert!(copied.starts_with("1xOP09-081\n"));
    cmd(app, DeckCommand::Open(None));
    assert!(draft(app).list.cards.is_empty());
    cmd(app, DeckCommand::Paste);
    assert_eq!(draft(app).list.leader, first.leader);
    let mut a = draft(app).list.cards;
    let mut b = first.cards;
    a.sort();
    b.sort();
    assert_eq!(a, b, "the pasted list is the copied one");
    assert!(texts_with(app, "These lines").is_empty());
}

#[test]
fn lines_that_werent_read_are_listed_and_a_paste_never_replaces_a_deck_unasked() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    cmd(app, DeckCommand::Open(None));
    clipboard(app, "1xOP09-081\r\n4xOP09-089\r\nOP09-08\r\nnonsense here\r\n");
    cmd(app, DeckCommand::Paste);
    assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH), "the cards that were read are in the deck");
    assert_eq!(count_of(&draft(app).list, STRONGER), 4);
    assert!(has(app, "These lines weren't read:"), "{:?}", texts(app));
    assert!(has(app, "OP09-08") && has(app, "nonsense here"));
    click(app, "OK");
    assert!(texts_with(app, "These lines").is_empty());

    let before = draft(app).list;
    clipboard(app, "1xOP09-042\n4xOP09-056\nwhat is this\n");
    cmd(app, DeckCommand::Paste);
    assert_eq!(draft(app).list, before, "nothing is replaced yet");
    assert!(has(app, "Replace this deck with the pasted list?"), "{:?}", texts(app));
    assert!(has(app, "what is this"));
    click(app, "Keep my deck");
    assert_eq!(draft(app).list, before);
    assert!(texts_with(app, "Replace this deck").is_empty());
    cmd(app, DeckCommand::Paste);
    click(app, "Replace deck");
    assert_eq!(draft(app).list.leader.as_deref(), Some("OP09-042"));
    assert_eq!(count_of(&draft(app).list, "OP09-056"), 4);
    assert!(!draft(app).saved);
}

#[test]
fn a_long_list_of_unread_lines_fits_the_window_and_scrolls() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    cmd(app, DeckCommand::Open(None));
    let mut text = "1xOP09-081\n".to_owned();
    for n in 0..60 {
        text += &format!("this is line number {n} and it is not a card\n");
    }
    clipboard(app, &text);
    cmd(app, DeckCommand::Paste);
    let dialog = one_of::<DeckDialog>(app);
    let inside = descendants(app, dialog)
        .into_iter()
        .filter(|&e| app.world().get::<Text>(e).is_some_and(|t| t.0.starts_with("this is line number")))
        .count();
    assert_eq!(inside, 60, "every line is listed");
    let panel = descendants(app, dialog)[0];
    let window = Rect::from_corners(Vec2::ZERO, Vec2::new(1280.0, 800.0));
    let r = rect(app, panel);
    assert!(r.min.x >= window.min.x && r.min.y >= window.min.y && r.max.x <= window.max.x && r.max.y <= window.max.y, "{r:?}");
    assert!(button(app, "OK").is_some(), "the way out is in view");
    let ok_button = button(app, "OK").expect("OK");
    let ok = rect(app, ok_button);
    assert!(ok.max.y <= window.max.y);
}

#[test]
fn leaving_with_unsaved_changes_asks_once() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    cmd(app, DeckCommand::Open(None));
    cmd(app, DeckCommand::Close);
    assert!(button(app, "New deck").is_some(), "a deck nobody changed closes without a question");
    cmd(app, DeckCommand::Open(None));
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    cmd(app, DeckCommand::Close);
    assert!(has(app, "Leave without saving?"), "{:?}", texts(app));
    assert!(button(app, "New deck").is_none(), "still in the deck");
    click(app, "Keep editing");
    assert!(texts_with(app, "Leave without").is_empty());
    assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH));
    cmd(app, DeckCommand::Close);
    click(app, "Leave");
    assert!(button(app, "New deck").is_some(), "back in the list");
    assert!(texts_with(app, "Leave without").is_empty(), "and it asked only once");
    cmd(app, DeckCommand::Open(None));
    cmd(app, DeckCommand::SetLeader(teach));
    click(app, "Save");
    assert!(draft(app).saved);
    cmd(app, DeckCommand::Close);
    assert!(button(app, "New deck").is_some(), "a saved deck closes without a question");
}

#[test]
fn a_training_deck_opens_as_a_copy_and_saving_writes_only_under_mine() {
    let mut fx = fixture(small(), false);
    let hashes = |root: &Path| -> Vec<(PathBuf, Vec<u8>)> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_owned()];
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(&d).expect("folder").flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    out.push((p.clone(), std::fs::read(&p).expect("file")));
                }
            }
        }
        out.sort();
        out
    };
    let before = hashes(&fx.root);
    let sim_before = hashes(&fx.sim);
    let root = fx.root.clone();
    let app = &mut fx.app;
    click(app, "rocks");
    assert_eq!(draft(app).name, "rocks copy", "a copy, under a name that can be saved");
    assert!(draft(app).saved);
    assert!(draft(app).list.leader.is_some());
    click(app, "Save");
    let saved = root.join("decks/mine/rocks copy.txt");
    assert!(saved.is_file(), "written under decks/mine");
    assert!(draft(app).saved);
    let after = hashes(&root);
    let new: Vec<&PathBuf> = after.iter().map(|(p, _)| p).filter(|p| !before.iter().any(|(b, _)| b == *p)).collect();
    assert_eq!(new, vec![&saved], "nothing else was written");
    for (path, bytes) in &before {
        assert_eq!(after.iter().find(|(p, _)| p == path).map(|(_, b)| b), Some(bytes), "{path:?} is as it was");
    }
    cmd(app, DeckCommand::Close);
    click(app, "BB");
    click(app, "Save");
    assert!(root.join("decks/mine/BB.txt").is_file(), "a deck of the sim's saves as mine");
    assert_eq!(hashes(&fx.sim), sim_before, "the sim's folder is as it was");
}

#[test]
fn a_name_that_is_taken_asks_before_it_replaces() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    let list = DeckList::read(BLACKBEARD).0;
    optcg_play::decks::save_deck(&fx.root, "Taken", &list, false).expect("saved");
    cmd(app, DeckCommand::Open(None));
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    {
        let mut q = app.world_mut().query_filtered::<&mut EditableText, With<optcg_app::NameBox>>();
        q.single_mut(app.world_mut()).expect("the name box").editor_mut().set_text("Taken");
    }
    updates(app, 3);
    click(app, "Save");
    assert!(has(app, "A deck named Taken is already saved."), "{:?}", texts(app));
    let on_disk = std::fs::read_to_string(fx.root.join("decks/mine/Taken.txt")).expect("file");
    assert!(on_disk.contains("4xOP09-089"), "the saved deck is as it was");
    click(app, "Cancel");
    click(app, "Save");
    click(app, "Replace");
    let on_disk = std::fs::read_to_string(fx.root.join("decks/mine/Taken.txt")).expect("file");
    assert!(!on_disk.contains("4xOP09-089"), "now it is replaced");
    assert!(draft(app).saved);
    {
        let mut q = app.world_mut().query_filtered::<&mut EditableText, With<optcg_app::NameBox>>();
        q.single_mut(app.world_mut()).expect("the name box").editor_mut().set_text("../rocks");
    }
    updates(app, 3);
    click(app, "Save");
    assert_eq!(box_text::<NameBox>(app), "rocks", "the box offers the nearest allowed name");
    assert!(texts(app).iter().any(|t| t.contains("can't hold") && t.contains('.') && t.contains('/')), "{:?}", texts(app));
    assert!(fx.root.join("decks/rocks.txt").is_file(), "the training deck is still there");
    assert!(!fx.root.join("rocks.txt").exists(), "and nothing was written outside decks/mine");
    let mine: Vec<String> = std::fs::read_dir(fx.root.join("decks/mine"))
        .expect("the folder")
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    assert_eq!(mine.into_iter().filter(|n| n != "deleted" && n != ".unsaved").collect::<Vec<_>>(), vec!["Taken.txt".to_owned()]);
}

#[test]
fn deleting_a_deck_of_mine() {
    let mut fx = fixture(small(), true);
    let list = DeckList::read(BLACKBEARD).0;
    optcg_play::decks::save_deck(&fx.root, "Gone", &list, false).expect("saved");
    let root = fx.root.clone();
    let app = &mut fx.app;
    click(app, "Deck Builder");
    assert!(button(app, "Gone").is_some());
    click(app, "Gone");
    assert!(button(app, "Delete").is_some(), "a saved deck of mine can be deleted");
    click(app, "Delete");
    assert!(has(app, "Delete Gone?"), "{:?}", texts(app));
    assert!(root.join("decks/mine/Gone.txt").is_file(), "nothing has moved yet");
    click(app, "Keep deck");
    assert!(root.join("decks/mine/Gone.txt").is_file());
    click(app, "Delete");
    click(app, "Delete deck");
    assert!(!root.join("decks/mine/Gone.txt").exists());
    assert!(root.join("decks/mine/deleted/Gone.txt").is_file(), "it moved, nothing was lost");
    let said = texts_with(app, "Gone moved to decks/mine/deleted/");
    assert_eq!(said.len(), 1, "it says where the deck went: {:?}", texts(app));
    assert!(button(app, "Gone").is_none(), "the list no longer shows it");
    assert!(button(app, "New deck").is_some());
    click(app, "Back");
    assert_eq!(screen(app), Screen::Start);
    assert!(
        app.world().resource::<Library>().decks.iter().all(|d| d.file.name != "Gone"),
        "nor does the start screen"
    );
}

#[test]
fn the_start_screen_offers_a_saved_deck_and_keeps_its_picks() {
    let mut fx = fixture(small(), true);
    // A deck of mine that plays in this card set: Play vs AI puts only my own decks on my side.
    std::fs::create_dir_all(fx.root.join("decks/mine")).expect("my decks");
    std::fs::copy(fx.root.join("decks/rocks.txt"), fx.root.join("decks/mine/Zed rocks.txt")).expect("a deck of mine");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    blackbeard_from_list(app);
    click(app, "Save");
    cmd(app, DeckCommand::Close);
    click(app, "Back");
    assert_eq!(screen(app), Screen::Start);
    let names: Vec<String> = app.world().resource::<Library>().decks.iter().map(|d| d.file.name.clone()).collect();
    assert_eq!(names[0], "New deck", "decks of mine come first: {names:?}");
    assert!(names.contains(&"rocks".to_owned()));
    click(app, "Play vs AI");
    assert_eq!(screen(app), Screen::VsAi);
    assert!(button(app, "Start game").is_some(), "Play vs AI still has a deck to play: {:?}", texts(app));
    click(app, "Start game");
    assert_eq!(screen(app), Screen::Playing, "Play vs AI still plays");
}

fn blackbeard_from_list(app: &mut App) {
    click(app, "New deck");
    clipboard(app, BLACKBEARD);
    cmd(app, DeckCommand::Paste);
}

#[test]
fn keys_go_to_the_search_and_escape_steps_back() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    let search_box = one_of::<SearchBox>(app);
    assert_eq!(focus(app), Some(search_box), "the search box has the keys when a deck opens");
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    let stronger = card(app, STRONGER);
    cmd(app, DeckCommand::Add(stronger));
    let entity = deck_cards(app)[0].0;
    right_click(app, entity);
    assert!(app.world_mut().query::<&DeckReader>().iter(app.world()).count() == 1);

    press(app, KeyCode::Escape);
    assert!(app.world_mut().query::<&DeckReader>().iter(app.world()).count() == 0, "Esc closes the large view first");
    assert_eq!(focus(app), Some(search_box));
    press(app, KeyCode::Escape);
    assert_eq!(focus(app), None, "then it leaves the box");
    assert!(texts_with(app, "Leave without").is_empty());
    press(app, KeyCode::Escape);
    assert!(has(app, "Leave without saving?"), "then it asks to leave, as the deck has changes: {:?}", texts(app));
    press(app, KeyCode::Escape);
    assert!(texts_with(app, "Leave without").is_empty(), "Esc on the question keeps the deck");
    assert!(button(app, "New deck").is_none());

    let before = app.world().resource::<InputFocus>().get();
    assert_eq!(before, None);
    app.world_mut().write_message(KeyboardInput {
        key_code: KeyCode::KeyB,
        logical_key: Key::Character("b".into()),
        state: bevy::input::ButtonState::Pressed,
        text: Some("b".into()),
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    updates(app, 4);
    assert_eq!(focus(app), Some(search_box), "typing goes to the search box");
}

/// The cards of the list whose pictures and names lie wholly inside the grid's box.
fn full_rows(app: &mut App, grid: Rect) -> usize {
    let mut ys: Vec<i32> = grid_cards(app)
        .into_iter()
        .map(|(e, _)| rect(app, e))
        .filter(|r| r.min.y >= grid.min.y - 0.5 && r.max.y <= grid.max.y + 0.5)
        .map(|r| r.min.y.round() as i32)
        .collect();
    ys.sort_unstable();
    ys.dedup();
    ys.len()
}

#[test]
fn the_deck_is_across_the_top_and_the_list_across_the_bottom() {
    for (size, rows_in_view) in [(UVec2::new(1280, 800), 2), (UVec2::new(1600, 1000), 3)] {
        let mut fx = fixture(size, false);
        let app = &mut fx.app;
        blackbeard(app);
        updates(app, 4);
        let (w, h) = (size.x as f32, size.y as f32);
        let grid_entity = one_of::<CardGrid>(app);
        let grid = rect(app, grid_entity);
        let mut cards: Vec<(f32, Rect)> = grid_cards(app)
            .into_iter()
            .map(|(e, _)| rect(app, e))
            .map(|r| (r.min.y.round(), r))
            .collect();
        cards.sort_by(|a, b| a.partial_cmp_(b));
        let first_y = cards[0].0;
        let row: Vec<Rect> = cards.iter().filter(|(y, _)| *y == first_y).map(|(_, r)| *r).collect();
        let (cols, cell) = columns(grid.width());
        assert_eq!(row.len(), cols, "{size:?}: the row is as full as the grid's width allows");
        assert!(cell >= 88.0);
        let right = row.iter().map(|r| r.max.x).fold(0.0, f32::max);
        let left = row.iter().map(|r| r.min.x).fold(f32::MAX, f32::min);
        assert!((grid.max.x - right).abs() <= 1.5, "{size:?}: no strip at the right edge: grid {grid:?}, cards end at {right}");
        assert!((left - grid.min.x).abs() <= 1.5);
        assert!(grid.width() > w * 0.9, "{size:?}: the list has the full width, not a third of it: {grid:?}");
        assert!(grid.max.y <= h + 0.5, "{size:?}: the list ends inside the window");
        assert!(
            full_rows(app, grid) >= rows_in_view,
            "{size:?}: {rows_in_view} full rows of cards are in view, grid {grid:?}, rows of {}",
            app.world().resource::<GridView>().row_height
        );
        let rows = deck_cards(app);
        assert_eq!(rows.len(), 16, "Zach's Blackbeard deck has 16 different cards besides its Leader");
        let rows_box = one_of_region(app, "rows");
        let area = rect(app, rows_box);
        for (e, c) in &rows {
            let r = rect(app, *e);
            assert!(
                r.min.x >= area.min.x - 0.5 && r.max.x <= area.max.x + 0.5 && r.min.y >= area.min.y - 0.5 && r.max.y <= area.max.y + 0.5,
                "{size:?}: {} is inside the deck's area {area:?}: {r:?}",
                db(app).def(*c).id
            );
            assert!(r.max.y <= grid.min.y, "{size:?}: the deck is above the list");
        }
        for heading in ["Characters 38", "Events 8", "Stages 4"] {
            assert!(has(app, heading), "{heading}");
        }
        let search_box = one_of::<SearchBox>(app);
        let search = rect(app, search_box);
        let filters = button(app, "Cost").map(|e| rect(app, e)).expect("the filter row");
        assert!(search.max.y <= filters.min.y + 0.5 && filters.max.y <= grid.min.y + 0.5, "{size:?}: search, filters and list stack without overlap");
        assert!(area.max.y <= search.min.y, "{size:?}: the deck's area is above the search box");
    }
}

/// The deck's rows, by the one scrolling node of the screen that is as wide as the deck's cards need.
fn one_of_region(app: &mut App, _which: &str) -> Entity {
    let mut q = app.world_mut().query::<(Entity, &ComputedNode, &Node)>();
    let found: Vec<(Entity, f32)> = q
        .iter(app.world())
        .filter(|(_, c, n)| n.overflow.y == OverflowAxis::Scroll && c.size().x > 300.0 && c.size().x < 1400.0 && c.size().y > 100.0 && c.size().y < 260.0)
        .map(|(e, c, _)| (e, c.size().x))
        .collect();
    assert_eq!(found.len(), 1, "the deck's scrolling rows: {found:?}");
    found[0].0
}

#[test]
fn a_name_that_doesnt_fit_ends_in_an_ellipsis_between_letters() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    let db = db(app);
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    let long = *catalog_for(&db, Some(teach), DeckFormat::Standard, &base(&db, teach))
        .shown
        .iter()
        .max_by_key(|&&c| db.def(c).name.chars().count())
        .expect("a card");
    let name = db.def(long).name.clone();
    assert!(name.chars().count() > 25, "{name}");
    search(app, &db.def(long).id);
    updates(app, 12);
    let entity = grid_card(app, long).expect("drawn");
    let caption = descendants(app, entity)
        .into_iter()
        .find(|&e| app.world().get::<Text>(e).is_some_and(|t| plain(&t.0).starts_with(&plain(&name[..3]))))
        .expect("the caption");
    let shown = app.world().get::<Text>(caption).expect("text").0.clone();
    assert!(shown.ends_with('\u{2026}'), "{shown:?} of {name:?}");
    let kept = shown.trim_end_matches('\u{2026}');
    assert!(name.starts_with(kept), "a cut between letters: {shown:?} of {name:?}");
    let (text, card_box) = (rect(app, caption), rect(app, entity));
    assert!(text.max.x <= card_box.max.x + 1.0, "it fits: {text:?} in {card_box:?}");
    search(app, "Brook");
    updates(app, 8);
    for (e, c) in grid_cards(app) {
        let full = db.def(c).name.clone();
        let caption = descendants(app, e)
            .into_iter()
            .find(|&d| app.world().get::<Text>(d).is_some_and(|t| t.0.starts_with(full.chars().next().unwrap_or(' '))))
            .map(|d| app.world().get::<Text>(d).expect("text").0.clone());
        if let Some(shown) = caption.filter(|s| s.ends_with('\u{2026}')) {
            assert!(full.starts_with(shown.trim_end_matches('\u{2026}')), "{shown} of {full}");
        }
    }
}

#[test]
fn scrolling_one_row_spawns_at_most_three_rows_of_cards() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    updates(app, 4);
    let total = app.world().resource::<GridView>().shown.len();
    assert!(total > 300, "{total} cards fit Teach");
    let (rh, cols) = {
        let v = app.world().resource::<GridView>();
        (v.row_height, v.columns)
    };
    let grid_box = one_of::<CardGrid>(app);
    let grid_h = rect(app, grid_box).height();
    assert!(rh > 100.0 && cols >= 12, "{rh} {cols}");
    let drawn = |app: &mut App| app.world_mut().query::<&GridRow>().iter(app.world()).count();
    let view_rows = (grid_h / rh).ceil() as usize;
    assert!(drawn(app) <= view_rows + 3, "{} rows for a view of about {view_rows}", drawn(app));
    assert!(grid_cards(app).len() <= (view_rows + 3) * cols, "only the rows in view are drawn, not {total}");
    let grid = one_of::<CardGrid>(app);
    for step in 1..=5 {
        let before = app.world().resource::<GridView>().rows_spawned;
        app.world_mut().get_mut::<ScrollPosition>(grid).expect("scroll").y = rh * step as f32;
        updates(app, 2);
        let spawned = app.world().resource::<GridView>().rows_spawned - before;
        assert!((1..=3).contains(&spawned), "one row of scrolling spawned {spawned} rows");
        assert!(drawn(app) <= view_rows + 3);
    }
    // The place is kept when a card is added or taken out.
    let at = app.world().get::<ScrollPosition>(grid).expect("scroll").y;
    let (entity, card_idx) = grid_cards(app).into_iter().next().expect("a card in view");
    click_entity(app, entity);
    assert_eq!(app.world().get::<ScrollPosition>(grid).expect("scroll").y, at, "adding keeps the place");
    let row = deck_cards(app)[0].0;
    click_entity(app, row);
    assert_eq!(app.world().get::<ScrollPosition>(grid).expect("scroll").y, at, "taking out keeps it");
    assert_eq!(count_of(&draft(app).list, &db(app).def(card_idx).id), 0);
    // A new search or filter goes to the top.
    search(app, "pirates");
    assert_eq!(app.world().get::<ScrollPosition>(grid).expect("scroll").y, 0.0, "a search goes to the top");
    app.world_mut().get_mut::<ScrollPosition>(grid).expect("scroll").y = rh * 2.0;
    updates(app, 2);
    click(app, "Type (3)");
    click(app, "Character");
    assert_eq!(app.world().get::<ScrollPosition>(grid).expect("scroll").y, 0.0, "a filter goes to the top");
}

#[test]
fn the_bars_and_the_counter_line_stay_in_view_when_the_deck_is_long() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    let db = db(app);
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    let pool = catalog_for(&db, Some(teach), DeckFormat::Standard, &base(&db, teach)).shown;
    for &c in pool.iter().take(50) {
        app.world_mut().write_message(DeckCommand::Add(c));
    }
    updates(app, 6);
    assert_eq!(deck_cards(app).len(), 50, "fifty different cards");
    let line = texts_with(app, "Counter").into_iter().next().expect("the counter line");
    let entity = {
        let mut q = app.world_mut().query::<(Entity, &Text)>();
        q.iter(app.world()).find(|(_, t)| t.0 == line).map(|(e, _)| e).expect("its node")
    };
    let line_box = rect(app, entity);
    assert!(line_box.max.y <= 800.0 && line_box.min.y >= 0.0, "{line_box:?}");
    let cost = {
        let mut q = app.world_mut().query::<(Entity, &Text)>();
        let all: Vec<Entity> = q.iter(app.world()).filter(|(_, t)| t.0 == "Cost").map(|(e, _)| e).collect();
        all.into_iter()
            .min_by(|a, b| rect(app, *a).min.y.partial_cmp(&rect(app, *b).min.y).expect("numbers"))
            .expect("the Cost label of the bars")
    };
    assert!(rect(app, cost).max.y <= line_box.min.y + 1.0, "the bars sit above the counter line");
    let (area, scrolls) = {
        let mut q = app.world_mut().query::<(&ComputedNode, &Node, &ScrollPosition)>();
        let found = q
            .iter(app.world())
            .find(|(c, n, _)| n.overflow.y == OverflowAxis::Scroll && c.content_size().y > c.size().y + 1.0 && c.size().x < 440.0 * 2.0)
            .map(|(c, _, _)| (c.size().y, true));
        found.unwrap_or((0.0, false))
    };
    assert!(scrolls && area > 0.0, "the deck's rows scroll by themselves");
}

#[test]
fn a_picture_that_isnt_there_yet_shows_the_plain_card_and_appears_by_itself() {
    use optcg_app::art::{ArtSources, CardArt};
    let mut fx = fixture(small(), false);
    let art_dir = TempDir::new("deck-art");
    let sim = TempDir::new("deck-art-sim");
    let server = fx.app.world().resource::<AssetServer>().clone();
    fx.app.insert_resource(CardArt::new(
        art_dir.0.clone(),
        ArtSources { app: sim.0.clone(), updates: None },
        server,
    ));
    let app = &mut fx.app;
    click(app, "New deck");
    updates(app, 6);
    let first = grid_cards(app)[0];
    let id = db(app).def(first.1).id.clone();
    let pic = descendants(app, first.0)[0];
    assert!(app.world().get::<ImageNode>(pic).is_none(), "no picture yet");
    assert!(
        words_under(app, first.0).iter().any(|t| t.contains(&id)),
        "the plain card says which card it is: {:?}",
        words_under(app, first.0)
    );
    let set = id.split('-').next().expect("a set").to_owned();
    let small = art_dir.0.join(format!("{set}/{id}_small.jpg"));
    std::fs::create_dir_all(small.parent().expect("folder")).expect("folder");
    std::fs::write(&small, b"not really a jpg").expect("file");
    std::thread::sleep(std::time::Duration::from_millis(600));
    updates(app, 4);
    assert!(app.world().get::<ImageNode>(pic).is_some(), "the picture came by itself");
    assert!(
        !words_under(app, first.0).iter().any(|t| t.contains(&format!("{id}\n"))),
        "and the plain face went"
    );
}

// ---------------------------------------------------------------------------------------------
// Copies, undo, keys, search, banned cards, sorting, saving under a name, the Leader's limits.

fn key_with(app: &mut App, code: KeyCode, key: Key, state: bevy::input::ButtonState) {
    app.world_mut().write_message(KeyboardInput {
        key_code: code,
        logical_key: key,
        state,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
    updates(app, 2);
}

fn shift(app: &mut App, down: bool) {
    let state = if down { bevy::input::ButtonState::Pressed } else { bevy::input::ButtonState::Released };
    key_with(app, KeyCode::ShiftLeft, Key::Shift, state);
}

/// Cmd and a letter, as a Mac keyboard reports it.
fn chord(app: &mut App, code: KeyCode, letter: &str) {
    use bevy::input::ButtonState::{Pressed, Released};
    key_with(app, KeyCode::SuperLeft, Key::Super, Pressed);
    key_with(app, code, Key::Character(letter.into()), Pressed);
    key_with(app, code, Key::Character(letter.into()), Released);
    key_with(app, KeyCode::SuperLeft, Key::Super, Released);
}

fn set_name(app: &mut App, name: &str) {
    let mut q = app.world_mut().query_filtered::<&mut EditableText, With<NameBox>>();
    q.single_mut(app.world_mut()).expect("the name box").editor_mut().set_text(name);
    updates(app, 3);
}

fn shown(app: &App) -> Vec<CardIdx> {
    app.world().resource::<GridView>().shown.clone()
}

fn new_deck_with_leader(app: &mut App, leader: &str) -> CardIdx {
    click(app, "New deck");
    let l = card(app, leader);
    cmd(app, DeckCommand::SetLeader(l));
    updates(app, 3);
    l
}

#[test]
fn a_click_adds_one_never_past_four_and_shift_fills_up_to_four() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    new_deck_with_leader(app, TEACH);
    let stronger = card(app, STRONGER);
    search(app, STRONGER);
    for _ in 0..5 {
        let e = grid_card(app, stronger).expect("Stronger is in the list");
        click_entity(app, e);
    }
    assert_eq!(count_of(&draft(app).list, STRONGER), 4, "the fifth click adds nothing");
    for _ in 0..4 {
        click(app, "Undo");
    }
    assert_eq!(count_of(&draft(app).list, STRONGER), 0, "the fifth click was no step to take back");
    let e = grid_card(app, stronger).expect("still there");
    click_entity(app, e);
    shift(app, true);
    let e = grid_card(app, stronger).expect("still there");
    click_entity(app, e);
    shift(app, false);
    assert_eq!(count_of(&draft(app).list, STRONGER), 4, "shift and a click fills up to 4, not 4 more");
}

#[test]
fn a_card_that_allows_any_number_takes_four_more_with_shift() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    let db = db(app);
    let (leader, any) = db
        .rules()
        .any_number
        .iter()
        .filter_map(|id| db.idx(id))
        .find_map(|c| {
            (0..db.len())
                .map(|i| CardIdx(i as u16))
                .find(|&l| {
                    is_card(db.def(l))
                        && db.def(l).kind == CardKind::Leader
                        && fits_leader(db.def(l), db.def(c), DeckFormat::Standard, &db)
                        && standard_unbanned(&db, c)
                })
                .map(|l| (l, c))
        })
        .expect("a card that allows any number, and a Leader that can use it");
    click(app, "New deck");
    cmd(app, DeckCommand::SetLeader(leader));
    search(app, &db.def(any).id);
    let id = db.def(any).id.clone();
    shift(app, true);
    for want in [4, 8] {
        let e = grid_card(app, any).expect("the card is in the list");
        click_entity(app, e);
        assert_eq!(count_of(&draft(app).list, &id), want);
    }
    shift(app, false);
    let e = grid_card(app, any).expect("the card is in the list");
    click_entity(app, e);
    assert_eq!(count_of(&draft(app).list, &id), 9, "a click adds one");
    cmd(app, DeckCommand::Copy);
    let copied = on_the_pad(app);
    assert!(copied.contains(&format!("9x{id}\n")) && !copied.contains("10x"), "the sim reads one digit: {copied}");
    cmd(app, DeckCommand::Add(any));
    cmd(app, DeckCommand::Add(any));
    cmd(app, DeckCommand::Add(any));
    cmd(app, DeckCommand::Copy);
    let copied = on_the_pad(app);
    assert!(copied.contains(&format!("9x{id}\n3x{id}\n")), "12 copies on two lines: {copied}");
    cmd(app, DeckCommand::Open(None));
    cmd(app, DeckCommand::Paste);
    assert_eq!(count_of(&draft(app).list, &id), 12, "our own reader gives the sum");
}

#[test]
fn in_the_deck_a_click_takes_one_out_and_shift_takes_all_out() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    let (e, c) = deck_cards(app).into_iter().find(|(_, c)| count_of(&draft(app).list, &db(app).def(*c).id) == 4).expect("a card with 4 copies");
    let id = db(app).def(c).id.clone();
    click_entity(app, e);
    assert_eq!(count_of(&draft(app).list, &id), 3);
    shift(app, true);
    let e = deck_cards(app).into_iter().find(|(_, x)| *x == c).expect("still in the deck").0;
    click_entity(app, e);
    shift(app, false);
    assert_eq!(count_of(&draft(app).list, &id), 0, "shift and a click takes them all out");
    assert!(draft(app).list.cards.iter().all(|(known, _)| *known != id));
}

#[test]
fn hovering_a_card_in_the_deck_shows_a_minus_and_a_plus_that_work() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    pickable(app);
    updates(app, 4);
    let c = card(app, "OP09-098");
    let cell = |app: &mut App| deck_cards(app).into_iter().find(|(_, x)| *x == c).expect("in the deck").0;
    let visible = |app: &mut App| -> Vec<bool> {
        let mut q = app.world_mut().query::<(&Steppers, &Visibility)>();
        q.iter(app.world()).map(|(_, v)| *v != Visibility::Hidden).collect()
    };
    assert!(visible(app).iter().all(|v| !v), "no − or + while the pointer is elsewhere");
    let hovered = cell(app);
    let at = rect(app, hovered).center();
    mouse(app, at, bevy::picking::pointer::PointerAction::Move { delta: Vec2::ZERO });
    updates(app, 3);
    assert_eq!(visible(app).iter().filter(|v| **v).count(), 1, "the card under the pointer shows them, and only it");
    let step = |app: &mut App, which: StepButton| -> Entity {
        let root = cell(app);
        let mut q = app.world_mut().query::<(Entity, &StepButton)>();
        let found: Vec<Entity> = q.iter(app.world()).filter(|(_, k)| **k == which).map(|(e, _)| e).collect();
        found.into_iter().find(|&e| under(app, e, root)).expect("the button of this card")
    };
    assert_eq!(count_of(&draft(app).list, "OP09-098"), 3);
    let plus = step(app, StepButton::More);
    click_entity(app, plus);
    assert_eq!(count_of(&draft(app).list, "OP09-098"), 4, "+ adds one");
    let plus = step(app, StepButton::More);
    click_entity(app, plus);
    assert_eq!(count_of(&draft(app).list, "OP09-098"), 4, "+ never goes past the limit");
    let minus = step(app, StepButton::Less);
    click_entity(app, minus);
    assert_eq!(count_of(&draft(app).list, "OP09-098"), 3, "− takes one out");
    mouse(app, Vec2::new(5.0, 5.0), bevy::picking::pointer::PointerAction::Move { delta: Vec2::ZERO });
    updates(app, 3);
    assert!(visible(app).iter().all(|v| !v), "they go when the pointer does");
}

#[test]
fn a_real_right_click_reads_the_card_and_adds_nothing() {
    use bevy::picking::pointer::{PointerAction, PointerButton};
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    new_deck_with_leader(app, TEACH);
    let stronger = card(app, STRONGER);
    search(app, STRONGER);
    pickable(app);
    updates(app, 3);
    let target = grid_card(app, stronger).expect("in the list");
    let at = rect(app, target).center();
    mouse(app, at, PointerAction::Move { delta: Vec2::ZERO });
    mouse(app, at, PointerAction::Press(PointerButton::Secondary));
    mouse(app, at, PointerAction::Release(PointerButton::Secondary));
    updates(app, 3);
    assert_eq!(app.world_mut().query::<&DeckReader>().iter(app.world()).count(), 1, "the card is read large");
    assert_eq!(count_of(&draft(app).list, STRONGER), 0, "and the button that reads it adds nothing");
}

#[test]
fn undo_takes_back_each_change_and_clear_deck_asks_nothing() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    let before = draft(app).list;
    click(app, "Clear deck");
    assert!(draft(app).list.cards.is_empty() && draft(app).list.leader.is_none(), "Clear deck asks nothing");
    assert!(texts_with(app, "Clear deck?").is_empty());
    click(app, "Undo");
    assert_eq!(draft(app).list, before, "Undo brings the deck back");
    let teach_idx = card(app, TEACH);
    let stronger = card(app, STRONGER);
    cmd(app, DeckCommand::Remove(stronger));
    cmd(app, DeckCommand::ClearLeader);
    cmd(app, DeckCommand::SetFormat(DeckFormat::Unlimited));
    cmd(app, DeckCommand::SetLeader(teach_idx));
    for _ in 0..4 {
        click(app, "Undo");
    }
    assert_eq!(draft(app).list, before, "adding, removing, the Leader and the format each took a step");
    click(app, "Undo");
    assert!(draft(app).list.cards.is_empty() && draft(app).list.leader.is_none(), "the paste itself is the first step");
    assert!(draft(app).saved, "and the deck is back to the empty one that was opened");
}

#[test]
fn undo_keeps_fifty_steps_and_undoing_to_the_saved_deck_is_saved() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    assert!(draft(app).saved);
    let db = db(app);
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    assert!(!draft(app).saved);
    cmd(app, DeckCommand::Undo);
    assert!(draft(app).saved, "a deck back to what is on disk has nothing to save");
    cmd(app, DeckCommand::SetLeader(teach));
    let pool = catalog_for(&db, Some(teach), DeckFormat::Standard, &base(&db, teach)).shown;
    for &c in pool.iter().take(55) {
        app.world_mut().write_message(DeckCommand::Add(c));
    }
    updates(app, 4);
    assert_eq!(draft(app).list.cards.len(), 55);
    for _ in 0..60 {
        app.world_mut().write_message(DeckCommand::Undo);
    }
    updates(app, 4);
    let list = draft(app).list;
    assert_eq!(list.leader.as_deref(), Some(TEACH), "the Leader's step is the 51st from the end, so it stays");
    assert_eq!(list.cards.len(), 5, "50 steps back from 55 cards leaves 5");
}

#[test]
fn cmd_z_cmd_s_cmd_c_and_cmd_v_do_what_a_mac_user_expects() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    let root = fx.root.clone();
    click(app, "New deck");
    let search_box = one_of::<SearchBox>(app);
    assert_eq!(focus(app), Some(search_box));
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    cmd(app, DeckCommand::Add(card(app, STRONGER)));
    chord(app, KeyCode::KeyZ, "z");
    assert_eq!(count_of(&draft(app).list, STRONGER), 0, "Cmd+Z takes the last change back, though the search box has the keys");
    chord(app, KeyCode::KeyS, "s");
    assert!(root.join("decks/mine/New deck.txt").is_file(), "Cmd+S saves");
    assert!(draft(app).saved);
    let typed: Vec<String> = {
        let mut q = app.world_mut().query_filtered::<&EditableText, With<SearchBox>>();
        q.iter(app.world()).map(|t| t.value().to_string()).collect()
    };
    assert_eq!(typed, vec![String::new()], "the letters of a shortcut aren't typed");

    clipboard(app, "keep me");
    chord(app, KeyCode::KeyC, "c");
    assert_eq!(
        on_the_pad(app),
        draft(app).list.copy_text(),
        "a text box keeps Cmd+C for words marked in it, and with none marked it copies the list"
    );
    press(app, KeyCode::Escape);
    assert_eq!(focus(app), None);
    chord(app, KeyCode::KeyC, "c");
    assert_eq!(
        on_the_pad(app),
        draft(app).list.copy_text(),
        "with no box in focus Cmd+C copies the list"
    );
    cmd(app, DeckCommand::Open(None));
    press(app, KeyCode::Escape);
    clipboard(app, BLACKBEARD);
    chord(app, KeyCode::KeyV, "v");
    assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH), "with no box in focus Cmd+V pastes the list");
    cmd(app, DeckCommand::Open(None));
    assert_eq!(focus(app), Some(search_box));
    clipboard(app, "a few words");
    chord(app, KeyCode::KeyV, "v");
    assert!(draft(app).list.leader.is_none(), "one line belongs to the box");
    clipboard(app, BLACKBEARD);
    chord(app, KeyCode::KeyV, "v");
    assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH), "several lines can't go in a box: they are a deck");
}

#[test]
fn a_click_outside_a_text_box_takes_the_keys_out_of_it() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    click(app, "New deck");
    assert!(focus(app).is_some());
    app.world_mut().write_message(bevy::input::mouse::MouseButtonInput {
        button: MouseButton::Left,
        state: bevy::input::ButtonState::Pressed,
        window: Entity::PLACEHOLDER,
    });
    updates(app, 3);
    assert_eq!(focus(app), None);
}

#[test]
fn a_search_finds_effects_and_an_empty_result_says_what_was_searched() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    new_deck_with_leader(app, TEACH);
    let db = db(app);
    search(app, "blocker 4");
    let list = shown(app);
    assert!(!list.is_empty());
    let ctx = Ctx::new(&db, printed());
    assert!(list.iter().all(|&c| db.def(c).cost == 4), "a lone 4 is a cost");
    assert!(list.iter().any(|&c| optcg_app::Keyword::Blocker.has(&ctx, db.def(c))));
    assert!(texts_with(app, "No card matches").is_empty());
    search(app, "zzzz qq");
    assert!(shown(app).is_empty());
    let said = texts_with(app, "No card matches \"zzzz qq\"");
    assert_eq!(said.len(), 1, "{:?}", texts(app));
    assert!(said[0].contains("effects"), "it says what was searched: {}", said[0]);
    assert_eq!(app.world_mut().query::<&EmptyNote>().iter(app.world()).count(), 1);
    search(app, "");
    assert!(texts_with(app, "No card matches").is_empty());
}

#[test]
fn banned_cards_are_hidden_in_standard_and_marked_when_shown() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    new_deck_with_leader(app, TEACH);
    let moria = card(app, MORIA);
    assert!(!shown(app).contains(&moria), "Standard hides what it bans");
    click(app, "More");
    click(app, "Show banned");
    assert!(shown(app).contains(&moria), "the chip brings it back");
    search(app, MORIA);
    let e = grid_card(app, moria).expect("drawn");
    assert!(words_under(app, e).contains(&"Banned".to_owned()), "marked: {:?}", words_under(app, e));
    assert!(ribbons_under(app, e).iter().any(|(r, _)| *r == Ribbon::Banned));
    click(app, "More (1)");
    click(app, "Standard");
    click(app, "Unlimited");
    click(app, "More (1)");
    click(app, "Show banned");
    assert!(shown(app).contains(&moria), "Unlimited hides nothing");
    let e = grid_card(app, moria).expect("drawn");
    assert!(!ribbons_under(app, e).iter().any(|(r, _)| *r == Ribbon::Banned), "and bans nothing");
}

#[test]
fn the_list_sorts_and_power_is_a_filter() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    let db = db(app);
    new_deck_with_leader(app, TEACH);
    click(app, "Sort: Newest set");
    click(app, "Cost, low to high");
    let costs: Vec<i8> = shown(app).iter().map(|&c| db.def(c).cost).collect();
    assert!(costs.windows(2).all(|w| w[0] <= w[1]));
    click(app, "Sort: Cost, low to high");
    click(app, "Power, high to low");
    let powers: Vec<i32> = shown(app).iter().map(|&c| db.def(c).power).collect();
    assert!(powers.windows(2).all(|w| w[0] >= w[1]));
    click(app, "Sort: Power, high to low");
    click(app, "Name, A to Z");
    let names: Vec<String> = shown(app).iter().map(|&c| plain(&db.def(c).name)).collect();
    assert!(names.windows(2).all(|w| w[0] <= w[1]));
    click(app, "Power");
    click(app, "5000");
    assert!(shown(app).iter().all(|&c| db.def(c).power == 5000) && !shown(app).is_empty());
    assert!(has(app, "Power (1)"));
}

#[test]
fn the_list_of_decks_shows_each_decks_leader_count_format_and_whether_it_plays() {
    let mut fx = fixture(small(), true);
    let list = DeckList::read(BLACKBEARD).0;
    optcg_play::decks::save_deck(&fx.root, "Mine One", &list, false).expect("a deck of mine");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    assert!(has(app, "Marshall.D.Teach"), "its Leader's name, as in print: {:?}", texts(app));
    assert!(texts(app).iter().filter(|t| *t == "50/50").count() >= 2, "its count");
    assert!(has(app, "Standard") && has(app, "Ready to play") || texts(app).iter().any(|t| t.contains("can't be played")), "{:?}", texts(app));
    let thumbs = app.world_mut().query::<&ThumbCard>().iter(app.world()).count();
    assert!(thumbs >= 7, "a small picture of each Leader: {thumbs}");
}

#[test]
fn saving_under_a_new_name_renames_the_deck_and_save_as_copy_keeps_both() {
    let mut fx = fixture(small(), true);
    let list = DeckList::read(BLACKBEARD).0;
    optcg_play::decks::save_deck(&fx.root, "Old name", &list, false).expect("a deck of mine");
    optcg_play::decks::save_deck(&fx.root, "Taken", &list, false).expect("a deck of mine");
    let root = fx.root.clone();
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "Old name");
    set_name(app, "Blackbeard deck");
    click(app, "Save");
    assert_eq!(
        texts_with(app, "Renamed Old name to Blackbeard deck").as_slice(),
        ["Renamed Old name to Blackbeard deck. The original is in decks/mine/deleted/Old name.txt"],
        "the line says where the original went: {:?}",
        texts(app)
    );
    assert!(root.join("decks/mine/Blackbeard deck.txt").is_file());
    assert!(!root.join("decks/mine/Old name.txt").exists(), "the old name is gone from the list");
    assert!(root.join("decks/mine/deleted/Old name.txt").is_file(), "the old file went where deleted decks go");
    cmd(app, DeckCommand::Close);
    assert!(button(app, "Blackbeard deck").is_some() && button(app, "Old name").is_none());

    click(app, "Blackbeard deck");
    click(app, "Save as copy");
    assert!(root.join("decks/mine/Blackbeard deck copy.txt").is_file(), "an unchanged name takes a free one");
    assert!(root.join("decks/mine/Blackbeard deck.txt").is_file(), "and the deck it was opened as stays");
    set_name(app, "Second");
    click(app, "Save as copy");
    assert!(root.join("decks/mine/Second.txt").is_file() && root.join("decks/mine/Blackbeard deck copy.txt").is_file());

    set_name(app, "Taken");
    click(app, "Save");
    assert!(has(app, "A deck named Taken is already saved."), "saving over another deck asks first: {:?}", texts(app));
    assert!(root.join("decks/mine/Second.txt").is_file(), "nothing moved yet");
    click(app, "Cancel");
    click(app, "Save");
    click(app, "Replace");
    assert!(root.join("decks/mine/deleted/Second.txt").is_file(), "the renamed deck's old file went to deleted");
    assert!(!root.join("decks/mine/Second.txt").exists());
}

#[test]
fn changing_the_leader_keeps_the_cards_and_says_how_many_dont_fit() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    let db = db(app);
    let before = draft(app).list;
    cmd(app, DeckCommand::ClearLeader);
    let buggy = card(app, "OP09-042");
    cmd(app, DeckCommand::SetLeader(buggy));
    updates(app, 3);
    let kept: u32 = draft(app).list.cards.iter().map(|(_, n)| u32::from(*n)).sum();
    assert_eq!(kept, 50, "the cards are kept");
    let misfit = optcg_app::misfit_copies(&draft(app).list, &db);
    assert!(misfit > 0);
    let line = format!("{misfit} cards don't fit this Leader");
    assert!(has(app, &line), "{line}: {:?}", texts(app));
    let marked = deck_cards(app).into_iter().filter(|(e, _)| ribbons_under(app, *e).iter().any(|(r, _)| *r == Ribbon::Misfit)).count();
    assert!(marked > 0, "the cards that don't fit are marked in the deck");
    assert!(problems(&draft(app).list, &db).iter().any(|p| p.contains("isn't blue")), "and the badge names them");
    click(app, "Take them out");
    assert_eq!(optcg_app::misfit_copies(&draft(app).list, &db), 0);
    assert!(texts_with(app, "don't fit this Leader").is_empty());
    assert!(draft(app).list.cards.len() < before.cards.len());
    click(app, "Undo");
    assert_eq!(optcg_app::misfit_copies(&draft(app).list, &db), misfit, "Undo brings the cards back");
    click(app, "Undo");
    click(app, "Undo");
    assert_eq!(draft(app).list, before, "and then the old Leader");
}

#[test]
fn a_black_leader_shows_only_black_cards_and_the_line_says_so() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    let leader = new_deck_with_leader(app, TEACH);
    let db = db(app);
    assert!(has(app, &format!("Leader: {}, black cards only", db.def(leader).name)), "{:?}", texts_with(app, "Leader"));
    assert!(has(app, "Color (1)") && has(app, "Type (3)"));
    assert!(!shown(app).is_empty());
    assert!(shown(app).iter().all(|&c| {
        db.def(c).colors.contains(&optcg_cards::Color::Black) && fits_leader(db.def(leader), db.def(c), DeckFormat::Standard, &db)
    }));
    click(app, "Color (1)");
    assert!(button(app, "Black").is_some(), "its own color can be switched");
    assert!(button(app, "Red").is_none(), "another color can't be on with this Leader");
}

#[test]
fn nami_shows_only_east_blue_cards_and_says_why_the_list_is_short() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    let nami = new_deck_with_leader(app, "P-117");
    let db = db(app);
    let ctx = Ctx::new(&db, printed());
    let line = leader_line(&ctx, Some(nami), DeckFormat::Standard);
    assert_eq!(line, "Leader: Nami, only blue East Blue cards");
    assert!(has(app, &line), "{:?}", texts_with(app, "Leader"));
    let list = shown(app);
    assert!(!list.is_empty());
    for &c in &list {
        assert!(fits_leader(db.def(nami), db.def(c), DeckFormat::Standard, &db));
    }
    search(app, "zoro");
    for &c in &shown(app) {
        assert!(fits_leader(db.def(nami), db.def(c), DeckFormat::Standard, &db), "a search can't bring in a card she may not use");
    }
    click(app, "Archetype");
    assert!(button(app, "East Blue").is_some(), "with a Leader only the types its cards have");
    assert_eq!(
        app.world_mut().query_filtered::<&Node, With<FindBox>>().iter(app.world()).count(),
        1,
        "the small search box"
    );
}

#[test]
fn two_chips_in_one_button_widen_two_buttons_narrow_and_clear_resets_what_the_person_set() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    let teach = new_deck_with_leader(app, TEACH);
    let db = db(app);
    let all = shown(app);
    click(app, "Cost");
    click(app, "4");
    let four = shown(app).len();
    click(app, "5");
    let both = shown(app);
    assert!(both.len() > four && both.iter().all(|&c| matches!(db.def(c).cost, 4 | 5)), "two chips in one button widen");
    assert!(has(app, "Cost (2)"));
    click(app, "Type (3)");
    click(app, "Character");
    click(app, "Stage");
    assert!(shown(app).len() < both.len() && shown(app).iter().all(|&c| db.def(c).kind == CardKind::Event), "two buttons narrow");
    assert!(has(app, "Clear (4)"), "two costs and two kinds taken off: {:?}", texts_with(app, "Clear"));
    click(app, "Clear (4)");
    assert_eq!(shown(app), all, "Clear gives back the Leader's color and kinds, and nothing else");
    assert!(has(app, "Color (1)") && has(app, "Type (3)"));
    assert_eq!(draft(app).list.leader.as_deref(), Some(db.def(teach).id.as_str()));
}

#[test]
fn a_panel_closes_with_esc_and_never_covers_the_search_box() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    new_deck_with_leader(app, TEACH);
    let search_entity = one_of::<SearchBox>(app);
    let search_box = rect(app, search_entity);
    let buttons: Vec<(Entity, optcg_app::Group)> = {
        let mut q = app.world_mut().query::<(Entity, &FilterButton)>();
        q.iter(app.world()).map(|(e, b)| (e, b.0)).collect()
    };
    assert_eq!(buttons.len(), 9, "Color, Type, Cost, Counter, Keyword, Archetype, Set, Power and More");
    for (_, group) in buttons {
        let button = {
            let mut q = app.world_mut().query::<(Entity, &FilterButton)>();
            q.iter(app.world()).find(|(_, b)| b.0 == group).map(|(e, _)| e).expect("the button is drawn again")
        };
        let at = rect(app, button);
        click_entity(app, button);
        let panel_entity = one_of::<optcg_app::FilterPanel>(app);
        let panel = rect(app, panel_entity);
        assert!(panel.min.y >= at.max.y - 0.5, "{group:?}: the panel opens under its button");
        assert!(panel.max.y <= search_box.min.y || panel.min.y >= search_box.max.y, "{group:?}: it never covers the search box");
        press(app, KeyCode::Escape);
        assert_eq!(app.world_mut().query::<&optcg_app::FilterPanel>().iter(app.world()).count(), 0, "{group:?}: Esc closes it");
    }
}

#[test]
fn the_block_filter_has_x_for_999_and_999_is_never_shown() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    new_deck_with_leader(app, TEACH);
    click(app, "More");
    assert!(button(app, "X").is_some() && button(app, "1").is_some() && button(app, "5").is_some());
    assert!(texts(app).iter().all(|t| !t.contains("999")), "{:?}", texts(app));
    click(app, "X");
    let db = db(app);
    assert!(shown(app).iter().all(|&c| optcg_app::block_of(db.def(c), &db) == 999));
    cmd(app, DeckCommand::Close);
    let odd = (0..db.len())
        .map(|i| CardIdx(i as u16))
        .find(|&c| is_card(db.def(c)) && optcg_app::block_of(db.def(c), &db) == 999 && !db.def(c).id.contains("999") && !db.def(c).name.contains("999"));
    if let Some(card) = odd {
        cmd(app, DeckCommand::Read(card));
        assert!(texts(app).iter().all(|t| !t.contains("999")), "a card read large doesn't show its block");
    }
}

trait PartialCmp {
    fn partial_cmp_(&self, other: &Self) -> std::cmp::Ordering;
}

impl PartialCmp for (f32, Rect) {
    fn partial_cmp_(&self, other: &Self) -> std::cmp::Ordering {
        (self.0, self.1.min.x).partial_cmp(&(other.0, other.1.min.x)).expect("numbers")
    }
}

// ---- repairs after the review of Task 9: each finding has its test --------------------------------

use bevy::picking::pointer::{PointerAction, PointerButton};

fn put(fx: &Fixture, name: &str, bytes: &[u8]) {
    let dir = fx.root.join("decks/mine");
    std::fs::create_dir_all(&dir).expect("decks/mine");
    std::fs::write(dir.join(format!("{name}.txt")), bytes).expect("a deck file");
}

/// The names of the `*.txt` files in `dir`, sorted.
fn txt_names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "txt"))
        .map(|e| e.path().file_stem().expect("a name").to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// The bytes of every file in `dir`.
fn all_bytes(dir: &Path) -> Vec<Vec<u8>> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .map(|e| std::fs::read(e.path()).expect("a file"))
        .collect()
}

fn type_char(app: &mut App, code: KeyCode, c: &str) {
    for state in [bevy::input::ButtonState::Pressed, bevy::input::ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: Key::Character(c.into()),
            state,
            text: Some(c.into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        updates(app, 2);
    }
}

fn focus_on<C: Component>(app: &mut App) -> Entity {
    let e = one_of::<C>(app);
    app.world_mut().resource_mut::<InputFocus>().set(e, bevy::input_focus::FocusCause::Navigated);
    updates(app, 2);
    e
}

fn box_text<C: Component>(app: &mut App) -> String {
    let mut q = app.world_mut().query_filtered::<&EditableText, With<C>>();
    q.single(app.world()).expect("the box").value().to_string()
}

fn dialog_words(app: &mut App) -> Vec<String> {
    let mut q = app.world_mut().query_filtered::<Entity, With<DeckDialog>>();
    let found: Vec<Entity> = q.iter(app.world()).collect();
    found.into_iter().flat_map(|e| words_under(app, e)).collect()
}

fn on_builder(app: &mut App) -> bool {
    !texts(app).iter().any(|t| t == "Your decks")
}

/// The files of unsaved work in `decks/mine/.unsaved/`, without the locks.
fn unsaved_files(root: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root.join("decks/mine/.unsaved"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_none_or(|e| e != "lock"))
        .collect();
    found.sort();
    found
}

fn mine_of(fx: &Fixture) -> PathBuf {
    fx.root.join("decks/mine")
}

#[test]
fn a_rename_that_only_changes_how_letters_fold_keeps_the_deck_in_the_list() {
    for (old, new) in [("\u{c9}lan", "\u{e9}lan"), ("Stra\u{df}e", "Strasse"), ("E\u{301}lan", "\u{c9}lan"), ("Big", "big")] {
        let mut fx = fixture(small(), true);
        put(&fx, old, BLACKBEARD.as_bytes());
        let mine = mine_of(&fx);
        let app = &mut fx.app;
        click(app, "Deck Builder");
        cmd(app, DeckCommand::Open(Some(old.into())));
        set_name(app, new);
        let extra = card(app, "OP09-084");
        cmd(app, DeckCommand::Add(extra));
        cmd(app, DeckCommand::Save);
        assert!(dialog_words(app).is_empty(), "{old:?} to {new:?}: it is the same file, so nothing is asked: {:?}", dialog_words(app));
        let decks = txt_names(&mine);
        assert_eq!(decks.len(), 1, "{old:?} to {new:?}: the deck is still in the list: {decks:?}");
        let text = std::fs::read_to_string(mine.join(format!("{}.txt", decks[0]))).expect("the deck");
        assert!(text.contains("2xOP09-084"), "{old:?} to {new:?}: the file holds the new deck: {text}");
    }
}

#[test]
fn a_deck_the_app_cant_fully_read_opens_with_a_line_that_stays_and_save_keeps_the_original() {
    let latin: &[u8] = b"1xOP09-081\n4xOP09-089 Stronger\xe9\n4xOP09-095 caf\xe9\n3xOP09-098\n";
    let odd: &[u8] = b"1xOP09-081\n4xOP09-089\n4xOP09-O95 Laffitte\nnonsense line here\n";
    for (name, original) in [("Latin", latin), ("Odd", odd)] {
        let mut fx = fixture(small(), true);
        put(&fx, name, original);
        let mine = mine_of(&fx);
        let app = &mut fx.app;
        click(app, "Deck Builder");
        cmd(app, DeckCommand::Open(Some(name.into())));
        assert!(has(app, "2 lines of this deck weren't read"), "{name}: {:?}", texts(app));
        click(app, "Show them");
        assert!(!dialog_words(app).is_empty(), "the lines are listed");
        click(app, "OK");
        let extra = card(app, "OP09-084");
        cmd(app, DeckCommand::Add(extra));
        assert!(has(app, "2 lines of this deck weren't read"), "{name}: the line stays while the deck is worked on");
        cmd(app, DeckCommand::Save);
        assert!(dialog_words(app).is_empty(), "{name}: {:?}", dialog_words(app));
        assert!(
            all_bytes(&mine.join("deleted")).iter().any(|b| b == original),
            "{name}: the original, byte for byte, is in deleted/"
        );
        assert!(texts(app).iter().any(|t| t.contains("deleted") && t.contains("original")), "{name}: it says so: {:?}", texts(app));
        let saved = std::fs::read_to_string(mine.join(format!("{name}.txt"))).expect("saved");
        assert!(saved.contains("1xOP09-084") && !saved.contains('\u{fffd}'), "{name}: {saved}");
    }
}

#[test]
fn a_file_changed_from_outside_is_never_overwritten_without_a_question() {
    let outside = "1xOP09-042\n4xOP09-056\n";
    let asked = "BB was changed outside this app. Replace it, or save yours as a copy?";
    // Changed while the deck is open.
    let mut fx = fixture(small(), true);
    put(&fx, "BB", BLACKBEARD.as_bytes());
    let path = mine_of(&fx).join("BB.txt");
    let mine = mine_of(&fx);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    cmd(app, DeckCommand::Open(Some("BB".into())));
    std::fs::write(&path, outside).expect("changed from outside");
    let extra = card(app, "OP09-084");
    cmd(app, DeckCommand::Add(extra));
    cmd(app, DeckCommand::Save);
    assert!(dialog_words(app).iter().any(|w| w == asked), "{:?}", dialog_words(app));
    assert_eq!(std::fs::read_to_string(&path).expect("file"), outside, "nothing was written");
    click(app, "Replace");
    assert!(all_bytes(&mine.join("deleted")).iter().any(|b| b == outside.as_bytes()), "what was replaced is kept in deleted/");
    assert!(std::fs::read_to_string(&path).expect("file").contains("2xOP09-084"), "and the deck is saved");

    // Changed while the list of decks was up.
    let mut fx = fixture(small(), true);
    put(&fx, "BB", BLACKBEARD.as_bytes());
    let path = mine_of(&fx).join("BB.txt");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    std::fs::write(&path, outside).expect("changed from outside");
    cmd(app, DeckCommand::Open(Some("BB".into())));
    let extra = card(app, "OP09-084");
    cmd(app, DeckCommand::Add(extra));
    cmd(app, DeckCommand::Save);
    assert!(dialog_words(app).iter().any(|w| w == asked), "{:?}", dialog_words(app));
    assert_eq!(std::fs::read_to_string(&path).expect("file"), outside);

    // Taken away from outside: saving it asks too, and the copy keeps both.
    let mut fx = fixture(small(), true);
    put(&fx, "BB", BLACKBEARD.as_bytes());
    let path = mine_of(&fx).join("BB.txt");
    let mine = mine_of(&fx);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    cmd(app, DeckCommand::Open(Some("BB".into())));
    std::fs::write(&path, outside).expect("changed from outside");
    let extra = card(app, "OP09-084");
    cmd(app, DeckCommand::Add(extra));
    cmd(app, DeckCommand::Save);
    click(app, "Save as copy");
    assert_eq!(std::fs::read_to_string(&path).expect("file"), outside, "the other file is as it was");
    assert!(txt_names(&mine).iter().any(|n| n == "BB copy"), "{:?}", txt_names(&mine));

    let mut fx = fixture(small(), true);
    put(&fx, "BB", BLACKBEARD.as_bytes());
    let path = mine_of(&fx).join("BB.txt");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    cmd(app, DeckCommand::Open(Some("BB".into())));
    std::fs::remove_file(&path).expect("removed from outside");
    let extra = card(app, "OP09-084");
    cmd(app, DeckCommand::Add(extra));
    cmd(app, DeckCommand::Save);
    assert!(dialog_words(app).iter().any(|w| w == asked), "a deck taken away asks too: {:?}", dialog_words(app));
    assert!(!path.exists(), "and nothing was written");
}

#[test]
fn the_answer_to_a_question_applies_to_the_name_asked_and_the_boxes_take_no_keys() {
    let mut fx = fixture(small(), true);
    put(&fx, "A", b"1xOP09-081\n1xOP09-089\n");
    put(&fx, "AB", BLACKBEARD.as_bytes());
    let mine = mine_of(&fx);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    cmd(app, DeckCommand::Open(None));
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    set_name(app, "A");
    focus_on::<NameBox>(app);
    chord(app, KeyCode::KeyS, "s");
    assert!(has(app, "A deck named A is already saved."), "{:?}", texts(app));
    type_char(app, KeyCode::KeyB, "B");
    assert_eq!(box_text::<NameBox>(app), "A", "a question is up: the name box takes no keys");
    click(app, "Replace");
    assert_eq!(std::fs::read(mine.join("AB.txt")).expect("AB"), BLACKBEARD.as_bytes(), "AB wasn't asked about and is as it was");
    assert!(std::fs::read_to_string(mine.join("A.txt")).expect("A").contains("OP09-081"));
    assert!(all_bytes(&mine.join("deleted")).iter().any(|b| b == b"1xOP09-081\n1xOP09-089\n"), "the replaced A is kept");
}

#[test]
fn unsaved_work_is_kept_in_a_file_and_closing_the_window_asks_nothing() {
    let mut fx = fixture(small(), true);
    let root = fx.root.clone();
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "New deck");
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    let stronger = card(app, STRONGER);
    cmd(app, DeckCommand::Add(stronger));
    updates(app, 4);
    let text = unsaved_files(&root).first().map(|p| std::fs::read_to_string(p).unwrap_or_default()).unwrap_or_default();
    assert!(text.contains("New deck") && text.contains("OP09-081") && text.contains("1xOP09-089"), "{text:?}");
    let window = one_of::<bevy::window::PrimaryWindow>(app);
    app.world_mut().write_message(bevy::window::WindowCloseRequested { window });
    updates(app, 4);
    assert!(dialog_words(app).is_empty(), "closing the window asks nothing");
    assert_eq!(unsaved_files(&root).len(), 1, "and the work is still in the file");

    click(app, "Save");
    updates(app, 3);
    assert!(unsaved_files(&root).is_empty(), "Save removes it");
    cmd(app, DeckCommand::Add(stronger));
    updates(app, 3);
    assert_eq!(unsaved_files(&root).len(), 1);
    click(app, "Undo");
    updates(app, 3);
    assert!(unsaved_files(&root).is_empty(), "Undo back to the saved deck removes it");
    cmd(app, DeckCommand::Add(stronger));
    updates(app, 3);
    cmd(app, DeckCommand::Close);
    click(app, "Leave");
    updates(app, 3);
    assert!(unsaved_files(&root).is_empty(), "Leave without saving removes it");
}

fn unsaved_bytes_of_a_new_deck() -> Vec<u8> {
    let mut fx = fixture(small(), true);
    let root = fx.root.clone();
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "New deck");
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    let stronger = card(app, STRONGER);
    cmd(app, DeckCommand::Add(stronger));
    updates(app, 4);
    std::fs::read(unsaved_files(&root).first().expect("the unsaved file")).expect("the unsaved file")
}

/// Puts unsaved work where a run that ended left it: a file of a run that holds no lock.
fn leave_behind(root: &Path, run: &str, bytes: &[u8]) {
    let dir = root.join("decks/mine/.unsaved");
    std::fs::create_dir_all(&dir).expect("the folder");
    std::fs::write(dir.join(format!("{run}-1")), bytes).expect("left by an earlier run");
}

#[test]
fn the_next_list_of_decks_offers_the_unsaved_work_back() {
    let bytes = unsaved_bytes_of_a_new_deck();
    let mut fx = fixture(small(), true);
    leave_behind(&fx.root, "4242-1700000000000", &bytes);
    let root = fx.root.clone();
    let app = &mut fx.app;
    click(app, "Deck Builder");
    assert!(
        texts(app).iter().any(|t| t.starts_with("Unsaved changes to New deck from ")),
        "a line at the top of the list: {:?}",
        texts(app)
    );
    click(app, "Open");
    assert_eq!(unsaved_files(&root).len(), 1, "opened, the file is this run's own now");
    assert_eq!(draft(app).name, "New deck");
    assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH));
    assert_eq!(count_of(&draft(app).list, STRONGER), 1);
    assert!(!draft(app).saved, "it is still unsaved work");

    let mut fx = fixture(small(), true);
    leave_behind(&fx.root, "4242-1700000000000", &bytes);
    let root2 = fx.root.clone();
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "Throw away");
    assert!(unsaved_files(&root2).is_empty());
    assert!(all_bytes(&root2.join("decks/mine/deleted")).contains(&bytes), "it moved to deleted/");
    assert!(texts(app).iter().all(|t| !t.starts_with("Unsaved changes to")), "and the line is gone");
    let _ = root;
}

#[test]
fn when_the_unsaved_file_cant_be_written_a_line_says_so_and_nothing_crashes() {
    use std::os::unix::fs::PermissionsExt;
    let mut fx = fixture(small(), true);
    let mine = mine_of(&fx);
    std::fs::create_dir_all(&mine).expect("mine");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    std::fs::set_permissions(&mine, std::fs::Permissions::from_mode(0o555)).expect("read only");
    click(app, "New deck");
    let teach = card(app, TEACH);
    cmd(app, DeckCommand::SetLeader(teach));
    updates(app, 4);
    let said = texts_with(app, "Your changes can't be kept safe right now");
    std::fs::set_permissions(&mine, std::fs::Permissions::from_mode(0o755)).expect("writable again");
    assert_eq!(said.len(), 1, "{:?}", texts(app));
}

#[test]
fn esc_goes_one_step_at_a_time() {
    let mut fx = fixture(small(), true);
    put(&fx, "BB", BLACKBEARD.as_bytes());
    let app = &mut fx.app;
    click(app, "Deck Builder");
    cmd(app, DeckCommand::Open(Some("BB".into())));
    type_char(app, KeyCode::KeyK, "k");
    type_char(app, KeyCode::KeyU, "u");
    assert_eq!(box_text::<SearchBox>(app), "ku");
    click(app, "Keyword");
    assert_eq!(app.world_mut().query::<&optcg_app::FilterPanel>().iter(app.world()).count(), 1);
    let search_box = focus_on::<SearchBox>(app);
    press(app, KeyCode::Escape);
    assert_eq!(box_text::<SearchBox>(app), "", "the first Esc empties the search box");
    assert!(on_builder(app));
    press(app, KeyCode::Escape);
    assert_eq!(focus(app), None, "the second leaves the box");
    assert_eq!(app.world_mut().query::<&optcg_app::FilterPanel>().iter(app.world()).count(), 1, "the panel is still open");
    press(app, KeyCode::Escape);
    assert_eq!(app.world_mut().query::<&optcg_app::FilterPanel>().iter(app.world()).count(), 0, "the third closes the panel");
    assert!(on_builder(app));
    press(app, KeyCode::Escape);
    assert!(!on_builder(app), "and only the fourth leaves the screen: the deck had no changes");
    let _ = search_box;
}

#[test]
fn a_pasted_list_goes_into_the_deck_never_into_a_box_and_cmd_c_copies_the_list() {
    for in_name in [false, true] {
        let mut fx = fixture(small(), true);
        let app = &mut fx.app;
        click(app, "Deck Builder");
        cmd(app, DeckCommand::Open(None));
        clipboard(app, BLACKBEARD);
        let (before, e) = if in_name {
            let e = focus_on::<NameBox>(app);
            (box_text::<NameBox>(app), e)
        } else {
            let e = focus_on::<SearchBox>(app);
            (box_text::<SearchBox>(app), e)
        };
        chord(app, KeyCode::KeyV, "v");
        updates(app, 4);
        let after = app.world().get::<EditableText>(e).expect("the box").value().to_string();
        assert!(!after.contains("OP09") && !after.contains('\n'), "the box (name: {in_name}) takes none of the list: {before:?} to {after:?}");
        assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH), "the deck does");
        assert_eq!(draft(app).list.cards.len(), 16);
        assert!(shown(app).len() > 20, "the list still shows its cards, not the lines of the paste");
    }
    let mut fx = fixture(small(), true);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    cmd(app, DeckCommand::Open(None));
    clipboard(app, BLACKBEARD);
    cmd(app, DeckCommand::Paste);
    focus_on::<SearchBox>(app);
    clipboard(app, "before");
    chord(app, KeyCode::KeyC, "c");
    let got = |app: &mut App| on_the_pad(app);
    assert_eq!(got(app), draft(app).list.copy_text(), "Cmd+C copies the list when no text is marked, whatever box has the keys");
}

#[test]
fn a_list_without_a_leader_stays_without_one() {
    let text = "1xOP09-084\n4xOP09-089\n4xOP09-095\n";
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    open_with(app, text);
    assert_eq!(draft(app).list.leader, None, "the first single card is not made a Leader");
    assert_eq!(draft(app).list.cards.len(), 3);
    assert!(texts(app).iter().any(|t| t.contains("No Leader yet")), "{:?}", texts(app));
    cmd(app, DeckCommand::Copy);
    let copied = on_the_pad(app);
    cmd(app, DeckCommand::Open(None));
    clipboard(app, &copied);
    cmd(app, DeckCommand::Paste);
    assert_eq!(draft(app).list.leader, None, "what Copy list gives, Paste list takes back");
    let mut cards = draft(app).list.cards.clone();
    cards.sort();
    assert_eq!(cards, [("OP09-084".to_owned(), 1), ("OP09-089".to_owned(), 4), ("OP09-095".to_owned(), 4)]);
    search(app, TEACH);
    let teach = card(app, TEACH);
    let entity = grid_card(app, teach).expect("Teach is in the list of Leaders");
    click_entity(app, entity);
    assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH));
    assert_eq!(draft(app).list.cards.len(), 3, "choosing a Leader drops no card");
    click(app, "Change Leader");
    assert_eq!(draft(app).list.cards.len(), 3, "and neither does Change Leader");
}

#[test]
fn a_leader_the_card_list_doesnt_know_shows_its_number_and_can_be_replaced() {
    for through_the_button in [true, false] {
        let mut fx = fixture(small(), false);
        let app = &mut fx.app;
        open_with(app, "1xOP99-001\n4xOP09-089\n4xOP09-095\n");
        assert_eq!(draft(app).list.leader.as_deref(), Some("OP99-001"));
        assert!(texts(app).iter().any(|t| t.contains("OP99-001")), "its number is shown: {:?}", texts(app));
        if through_the_button {
            click(app, "Change Leader");
            assert_eq!(draft(app).list.leader, None);
        }
        search(app, TEACH);
        let teach = card(app, TEACH);
        let entity = grid_card(app, teach).expect("Teach is in the list");
        click_entity(app, entity);
        assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH), "replaced (button: {through_the_button})");
        assert_eq!(draft(app).list.cards.len(), 2);
    }
}

#[test]
fn a_right_click_reads_a_deck_card_anywhere_on_it_the_minus_and_plus_too() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    pickable(app);
    updates(app, 4);
    let c = card(app, "OP09-098");
    for (dx, dy, what) in [(-12.0, 0.0, "left of the middle"), (12.0, 0.0, "right of the middle"), (0.0, 30.0, "low on the card")] {
        let cell = deck_cards(app).into_iter().find(|(_, x)| *x == c).expect("in the deck").0;
        let at = rect(app, cell).center() + Vec2::new(dx, dy);
        let copies = count_of(&draft(app).list, "OP09-098");
        mouse(app, at, PointerAction::Move { delta: Vec2::ZERO });
        updates(app, 2);
        mouse(app, at, PointerAction::Press(PointerButton::Secondary));
        mouse(app, at, PointerAction::Release(PointerButton::Secondary));
        updates(app, 3);
        assert_eq!(app.world_mut().query::<&DeckReader>().iter(app.world()).count(), 1, "{what}: the card is read large");
        assert_eq!(count_of(&draft(app).list, "OP09-098"), copies, "{what}: no copy was added or taken");
        cmd(app, DeckCommand::Close);
        mouse(app, Vec2::new(5.0, 5.0), PointerAction::Move { delta: Vec2::ZERO });
    }
}

fn fifty_red_cards_under_teach(app: &App) -> String {
    let db = db(app);
    let mut text = format!("1x{TEACH}\n");
    let mut n = 0;
    for i in 0..db.len() {
        let def = db.def(CardIdx(i as u16));
        if n < 50 && is_card(def) && def.kind != CardKind::Leader && def.colors.iter().any(|c| format!("{c:?}").starts_with("Red")) {
            text += &format!("1x{}\n", def.id);
            n += 1;
        }
    }
    assert_eq!(n, 50);
    text
}

#[test]
fn many_problems_never_push_the_list_off_the_screen_and_panels_stay_in_the_window() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    let text = fifty_red_cards_under_teach(app);
    open_with(app, &text);
    updates(app, 4);
    let problems_now = problems(&draft(app).list, &db(app));
    assert!(problems_now.len() >= 20, "{} problems", problems_now.len());
    assert!(
        texts(app).iter().any(|t| *t == format!("50/50 {} problems", problems_now.len())),
        "the badge keeps the full number: {:?}",
        texts_with(app, "50/50")
    );
    let chip = {
        let mut q = app.world_mut().query_filtered::<Entity, With<ProblemChip>>();
        q.iter(app.world()).next().expect("a problem chip")
    };
    let band = app.world().get::<ChildOf>(chip).expect("in the band").parent();
    assert!(rect(app, band).height() <= 56.0, "the problems take two lines at most: {:?}", rect(app, band));
    let grid_entity = one_of::<CardGrid>(app);
    let grid = rect(app, grid_entity);
    assert!(full_rows(app, grid) >= 2, "two full rows of cards stay in view: {grid:?}");
    let groups: Vec<(Entity, optcg_app::Group)> = {
        let mut q = app.world_mut().query::<(Entity, &FilterButton)>();
        q.iter(app.world()).map(|(e, b)| (e, b.0)).collect()
    };
    for (_, group) in groups {
        let button = {
            let mut q = app.world_mut().query::<(Entity, &FilterButton)>();
            q.iter(app.world()).find(|(_, b)| b.0 == group).map(|(e, _)| e).expect("the button")
        };
        click_entity(app, button);
        updates(app, 3);
        let panel_entity = one_of::<optcg_app::FilterPanel>(app);
        let panel = rect(app, panel_entity);
        assert!(panel.max.y <= 800.5, "{group:?}: the panel ends inside the window: {panel:?}");
        press(app, KeyCode::Escape);
        press(app, KeyCode::Escape);
    }
}

#[test]
fn a_panel_keeps_its_place_when_a_chip_is_clicked() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    new_deck_with_leader(app, TEACH);
    click(app, "Archetype");
    let scroll_of = |app: &mut App| -> f32 {
        let panel = one_of::<optcg_app::FilterPanel>(app);
        app.world().get::<ScrollPosition>(panel).expect("a scrolling panel").y
    };
    let panel = one_of::<optcg_app::FilterPanel>(app);
    app.world_mut().get_mut::<ScrollPosition>(panel).expect("scroll").y = 120.0;
    updates(app, 3);
    assert!(scroll_of(app) > 100.0, "the panel scrolls: {}", scroll_of(app));
    let chips: Vec<Entity> = {
        let panel = one_of::<optcg_app::FilterPanel>(app);
        descendants(app, panel).into_iter().filter(|e| app.world().get::<Button>(*e).is_some()).collect()
    };
    click_entity(app, chips[chips.len() / 2]);
    updates(app, 3);
    assert!(scroll_of(app) > 100.0, "it keeps its place: {}", scroll_of(app));
}

#[test]
fn the_second_click_of_a_double_click_doesnt_count_when_another_card_moved_under_the_pointer() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    pickable(app);
    updates(app, 4);
    let before = draft(app).list;
    let c = card(app, "OP09-084");
    let cell = deck_cards(app).into_iter().find(|(_, x)| *x == c).expect("in the deck").0;
    let at = rect(app, cell).center() + Vec2::new(0.0, 30.0);
    mouse(app, at, PointerAction::Move { delta: Vec2::ZERO });
    click_at(app, at);
    click_at(app, at);
    let after = draft(app).list;
    let changed: Vec<&str> = before.cards.iter().filter(|(id, n)| count_of(&after, id) != *n).map(|(id, _)| id.as_str()).collect();
    assert_eq!(changed, ["OP09-084"], "only the card that was clicked lost its copy");
}

#[test]
fn the_line_goes_with_the_next_change_and_the_save_button_says_whether_there_is_anything_to_save() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    assert!(has(app, "Not saved yet") && button(app, "Save").is_some() && button(app, "Saved").is_none());
    click(app, "Save");
    assert!(texts(app).iter().any(|t| t.starts_with("Saved as")), "{:?}", texts(app));
    assert!(!has(app, "Not saved yet") && button(app, "Saved").is_some() && button(app, "Save").is_none(), "{:?}", texts(app));
    let extra = card(app, "OP09-084");
    cmd(app, DeckCommand::Add(extra));
    assert!(texts(app).iter().all(|t| !t.starts_with("Saved as")), "the line goes with the next change");
    assert!(has(app, "Not saved yet") && button(app, "Save").is_some());
}

#[test]
fn a_name_the_app_doesnt_allow_gets_the_nearest_allowed_one_and_a_line_on_what_was_wrong() {
    let mut fx = fixture(small(), true);
    put(&fx, "BB v1.2", BLACKBEARD.as_bytes());
    put(&fx, "E\u{301}lan", BLACKBEARD.as_bytes());
    let mine = mine_of(&fx);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    cmd(app, DeckCommand::Open(Some("BB v1.2".into())));
    let extra = card(app, "OP09-084");
    cmd(app, DeckCommand::Add(extra));
    cmd(app, DeckCommand::Save);
    assert_eq!(box_text::<NameBox>(app), "BB v12", "the box offers the nearest allowed name");
    let lines: Vec<String> = texts(app).into_iter().filter(|t| t.contains("can't hold")).collect();
    assert_eq!(lines.len(), 1, "one line: {:?}", texts(app));
    assert!(lines[0].contains('.'), "it names the character: {}", lines[0]);
    cmd(app, DeckCommand::Save);
    assert!(txt_names(&mine).iter().any(|n| n == "BB v12"), "{:?}", txt_names(&mine));
    cmd(app, DeckCommand::Close);
    cmd(app, DeckCommand::Open(Some("E\u{301}lan".into())));
    cmd(app, DeckCommand::Add(extra));
    cmd(app, DeckCommand::Save);
    assert!(texts(app).iter().all(|t| !t.contains("can't hold")), "an accent as two characters is a fine name");
    assert!(dialog_words(app).is_empty());
}

#[test]
fn a_word_is_looked_for_at_the_start_of_words() {
    let db = optcg_cards::testing::set_db("1.45b");
    let ctx = Ctx::new(&db, printed());
    let teach = db.idx(TEACH).expect("Teach");
    let filters = Filters { text: "K.O.".into(), ..Filters::base(Some(db.def(teach))) };
    let got = catalog(&ctx, Some(teach), DeckFormat::Standard, &filters).shown;
    assert!(!got.is_empty());
    for c in got {
        let d = db.def(c);
        let words = ctx.text(d).map_or(String::new(), |t| format!("{} {}", t.effect, t.trigger)).to_lowercase();
        let by_keyword = optcg_app::Keyword::ALL.iter().any(|k| k.label().to_lowercase().contains("k.o.") && k.has(&ctx, d));
        assert!(words.contains("k.o.") || by_keyword || d.name.to_lowercase().contains("k.o."), "{} {} has no K.O.", d.id, d.name);
    }
}

#[test]
fn two_decks_with_one_name_show_and_open_each_their_own() {
    let mut fx = fixture(small(), true);
    put(&fx, "rocks", b"1xOP09-042\n4xOP09-056\n");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    let mut rows: Vec<(f32, Entity)> = {
        let mut q = app.world_mut().query_filtered::<(Entity, &Children), With<Button>>();
        let all: Vec<(Entity, Vec<Entity>)> = q.iter(app.world()).map(|(e, c)| (e, c.to_vec())).collect();
        all.into_iter()
            .filter(|(_, c)| c.iter().any(|x| app.world().get::<Text>(*x).is_some_and(|t| t.0 == "rocks")))
            .map(|(e, _)| (rect(app, e).min.y, e))
            .collect()
    };
    rows.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(rows.len(), 2, "both show");
    click_entity(app, rows[0].1);
    assert_eq!((draft(app).name.as_str(), draft(app).list.leader.as_deref()), ("rocks", Some("OP09-042")), "the first is mine");
    cmd(app, DeckCommand::Close);
    let again = {
        let mut q = app.world_mut().query_filtered::<(Entity, &Children), With<Button>>();
        let all: Vec<(Entity, Vec<Entity>)> = q.iter(app.world()).map(|(e, c)| (e, c.to_vec())).collect();
        let mut rows: Vec<(f32, Entity)> = all
            .into_iter()
            .filter(|(_, c)| c.iter().any(|x| app.world().get::<Text>(*x).is_some_and(|t| t.0 == "rocks")))
            .map(|(e, _)| (rect(app, e).min.y, e))
            .collect();
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        rows[1].1
    };
    click_entity(app, again);
    assert_eq!(draft(app).name, "rocks copy", "the second is the training deck, opened as a copy");
    assert_ne!(draft(app).list.leader.as_deref(), Some("OP09-042"));
}

/// A Teach deck with a card that is banned, one that doesn't fit, one that doesn't work yet and one
/// that does nothing under Teach.
fn marked_deck(app: &App) -> String {
    let db = db(app);
    let teach = db.idx(TEACH).expect("Teach");
    let leader = db.def(teach);
    let all: Vec<&optcg_cards::CardDef> =
        (0..db.len()).map(|i| db.def(CardIdx(i as u16))).filter(|d| is_card(d) && d.kind != CardKind::Leader).collect();
    let banned_card = all.iter().find(|d| banned(d, DeckFormat::Standard, &db)).expect("a banned card");
    let misfit = all.iter().find(|d| !fits_leader(leader, d, DeckFormat::Standard, &db) && !banned(d, DeckFormat::Standard, &db)).expect("a misfit");
    let broken = all.iter().find(|d| fits_leader(leader, d, DeckFormat::Standard, &db) && !works(d)).expect("a card that doesn't work");
    let idle = all.iter().find(|d| fits_leader(leader, d, DeckFormat::Standard, &db) && idle_under(leader, d) && d.id != broken.id).expect("an idle card");
    format!("1x{TEACH}\n1x{}\n1x{}\n1x{}\n1x{}\n", banned_card.id, misfit.id, broken.id, idle.id)
}

#[test]
fn the_marks_in_the_deck_rows_are_seen_at_a_glance_and_the_legend_names_each_one() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    let text = marked_deck(app);
    open_with(app, &text);
    updates(app, 4);
    for words in ["Not working yet", "Doesn't fit this Leader", "Banned", "Does nothing with this Leader"] {
        assert!(has(app, words), "the legend names {words}: {:?}", texts(app));
    }
    let mut seen: Vec<(Ribbon, Color)> = Vec::new();
    {
        let mut q = app.world_mut().query::<(Entity, &Ribbon, &BackgroundColor)>();
        let all: Vec<(Entity, Ribbon, Color)> = q.iter(app.world()).map(|(e, r, b)| (e, *r, b.0)).collect();
        let rows: Vec<Entity> = deck_cards(app).into_iter().map(|(e, _)| e).collect();
        for (e, kind, color) in all {
            if rows.iter().any(|row| under(app, e, *row)) {
                assert!(rect(app, e).height() >= 6.0, "{kind:?} can be seen: {:?}", rect(app, e));
                let c = color.to_srgba();
                assert!(c.red.max(c.green).max(c.blue) > 0.45 && c.alpha > 0.85, "{kind:?} isn't dark on dark: {c:?}");
                if !seen.iter().any(|(k, _)| *k == kind) {
                    seen.push((kind, color));
                }
            }
        }
    }
    assert_eq!(seen.len(), 4, "{seen:?}");
    for (i, (a, ca)) in seen.iter().enumerate() {
        for (b, cb) in &seen[i + 1..] {
            let (x, y) = (ca.to_srgba(), cb.to_srgba());
            let apart = (x.red - y.red).abs() + (x.green - y.green).abs() + (x.blue - y.blue).abs();
            assert!(apart > 0.35, "{a:?} and {b:?} look alike: {x:?} {y:?}");
        }
    }
    let mut per_card: std::collections::HashMap<Vec<String>, usize> = std::collections::HashMap::new();
    for chip in app.world_mut().query::<&ProblemChip>().iter(app.world()) {
        if chip.cards.len() == 1 {
            *per_card.entry(chip.cards.clone()).or_default() += 1;
        }
    }
    assert!(per_card.values().all(|n| *n == 1), "one chip per card in the band: {per_card:?}");
}

#[test]
fn in_the_list_of_decks_the_columns_line_up() {
    let mut fx = fixture(small(), true);
    put(&fx, "A", BLACKBEARD.as_bytes());
    put(&fx, "A much longer name than the others have", BLACKBEARD.as_bytes());
    put(&fx, "Mid length", b"1xOP09-042\n4xOP09-056\n");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    let mut xs: Vec<i32> = {
        let mut q = app.world_mut().query::<(Entity, &Text)>();
        let found: Vec<(Entity, String)> = q.iter(app.world()).map(|(e, t)| (e, t.0.clone())).collect();
        found
            .into_iter()
            .filter(|(_, t)| t.strip_suffix("/50").is_some_and(|n| n.chars().all(|c| c.is_ascii_digit())))
            .map(|(e, _)| rect(app, e).min.x.round() as i32)
            .collect()
    };
    assert!(xs.len() >= 3, "{xs:?}");
    xs.dedup();
    xs.sort_unstable();
    xs.dedup();
    assert_eq!(xs.len(), 1, "the counts stand in one column: {xs:?}");
}

#[test]
fn the_worst_band_still_leaves_two_full_rows_of_cards_at_1280_by_800() {
    let mut fx = fixture(small(), true);
    let app = &mut fx.app;
    let mut text = fifty_red_cards_under_teach(app);
    text += "nonsense line here\n4xOP09-O95 Laffitte\n";
    let file = fx.root.join("decks/mine");
    std::fs::create_dir_all(&file).expect("mine");
    std::fs::write(file.join("W.txt"), &text).expect("a deck");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    cmd(app, DeckCommand::Open(Some("W".into())));
    set_name(app, "W v1.2");
    cmd(app, DeckCommand::Save);
    updates(app, 4);
    assert!(texts(app).iter().any(|t| t.contains("can't hold")), "the notice is up: {:?}", texts_with(app, "A deck"));
    assert!(texts(app).iter().any(|t| t.contains("weren't read")), "and the unread line");
    assert!(texts(app).iter().any(|t| t.starts_with("Can't be played yet")), "and the unplayable line");
    assert!(texts(app).iter().any(|t| t.contains("don't fit this Leader")), "and the misfit line");
    let grid_entity = one_of::<CardGrid>(app);
    let grid = rect(app, grid_entity);
    let row = app.world().resource::<GridView>().row_height;
    eprintln!("worst case: grid {grid:?} high {}, one row {row}, full rows {}", grid.height(), full_rows(app, grid));
    assert!(full_rows(app, grid) >= 2, "two full rows of cards: grid {grid:?}, row {row}");
}

// ---- repairs after the last review: each finding has its test --------------------------------------

use optcg_play::decks::unsaved_bytes;

/// A second run of the app on the same folder of decks as `fx`.
fn second_run(fx: &Fixture) -> Fixture {
    let mut other = fixture(small(), true);
    let sim = other.sim.clone();
    other.app.insert_resource(DeckFolders { root: fx.root.clone(), sim: Some(sim) });
    other
}

/// The run ends without a word: nothing of it is cleaned up. Gives back its folders.
fn crash(fx: Fixture) -> [TempDir; 3] {
    let Fixture { app, _dirs, .. } = fx;
    drop(app);
    _dirs
}

fn files_under(dir: &Path) -> std::collections::BTreeMap<PathBuf, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, found: &mut std::collections::BTreeMap<PathBuf, Vec<u8>>) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let below = path.strip_prefix(base).expect("below").to_owned();
            if path.is_dir() {
                found.insert(below, b"<folder>".to_vec());
                walk(base, &path, found);
            } else {
                found.insert(below, std::fs::read(&path).expect("a file"));
            }
        }
    }
    let mut found = std::collections::BTreeMap::new();
    walk(dir, dir, &mut found);
    found
}

#[test]
fn deleting_a_deck_with_unsaved_changes_keeps_the_file_and_the_changes_or_deletes_nothing() {
    use std::os::unix::fs::PermissionsExt;
    let mut fx = fixture(small(), true);
    let list = DeckList::read(BLACKBEARD).0;
    optcg_play::decks::save_deck(&fx.root, "Gone", &list, false).expect("saved");
    let mine = mine_of(&fx);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "Gone");
    let fewer = card(app, "OP09-099");
    cmd(app, DeckCommand::Remove(fewer));
    updates(app, 3);
    click(app, "Delete");
    let asked = dialog_words(app).join(" ");
    assert!(asked.contains("Gone.txt") && asked.contains("Gone (unsaved).txt") && asked.contains("unsaved changes"), "{asked}");

    std::fs::create_dir_all(mine.join("deleted")).expect("deleted/");
    std::fs::set_permissions(mine.join("deleted"), std::fs::Permissions::from_mode(0o555)).expect("read only");
    click(app, "Delete deck");
    std::fs::set_permissions(mine.join("deleted"), std::fs::Permissions::from_mode(0o755)).expect("writable again");
    assert!(mine.join("Gone.txt").is_file(), "when the changes can't be kept nothing is deleted");
    assert!(dialog_words(app).iter().any(|w| w.starts_with("Gone wasn't deleted")), "{:?}", dialog_words(app));
    assert!(all_bytes(&mine.join("deleted")).is_empty(), "and nothing is left behind");
    click(app, "OK");

    click(app, "Delete");
    click(app, "Delete deck");
    assert!(!mine.join("Gone.txt").exists());
    assert_eq!(std::fs::read(mine.join("deleted/Gone.txt")).expect("the file as it was"), list.file_text().into_bytes());
    let kept = std::fs::read_to_string(mine.join("deleted/Gone (unsaved).txt")).expect("the unsaved changes");
    assert!(kept.contains("3xOP09-099") && !kept.contains("4xOP09-099"), "{kept}");
    let said = texts_with(app, "Gone moved to");
    assert_eq!(said.len(), 1, "{:?}", texts(app));
    assert!(said[0].contains("deleted/Gone.txt") && said[0].contains("deleted/Gone (unsaved).txt"), "{}", said[0]);
}

#[test]
fn a_rename_of_a_file_changed_outside_asks_the_question_of_a_save_and_keeps_both() {
    let mut fx = fixture(small(), true);
    put(&fx, "X", BLACKBEARD.as_bytes());
    let mine = mine_of(&fx);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "X");
    let fewer = card(app, "OP09-099");
    cmd(app, DeckCommand::Remove(fewer));
    set_name(app, "Y");
    let outside = "1xOP09-042\n4xOP09-056\n";
    std::fs::write(mine.join("X.txt"), outside).expect("changed outside");
    click(app, "Save");
    assert_eq!(dialog_words(app).first().map(String::as_str), Some("X was changed outside this app. Replace it, or save yours as a copy?"));
    assert!(button(app, "Replace").is_some() && button(app, "Save as copy").is_some() && button(app, "Cancel").is_some());
    assert_eq!(txt_names(&mine), ["X"], "nothing was written");
    click(app, "Replace");
    assert_eq!(txt_names(&mine), ["Y"]);
    assert_eq!(std::fs::read(mine.join("deleted/X.txt")).expect("the newer file"), outside.as_bytes(), "both are kept");
}

#[test]
fn the_notes_of_a_deck_file_are_kept_through_save_rename_and_save_as_copy() {
    let mut fx = fixture(small(), true);
    let notes = "// Blackbeard, locals 12 Dec\n// cut 1 Kuzan for Laffitte\n";
    put(&fx, "N", format!("{notes}{BLACKBEARD}").as_bytes());
    let mine = mine_of(&fx);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "N");
    assert!(texts(app).iter().all(|t| !t.contains("weren't read") && !t.contains("wasn't read")), "a note is a line that was read");
    let fewer = card(app, "OP09-099");
    cmd(app, DeckCommand::Remove(fewer));
    click(app, "Save");
    let saved = std::fs::read_to_string(mine.join("N.txt")).expect("saved");
    assert!(saved.starts_with(notes), "the notes are first, in order: {saved}");
    cmd(app, DeckCommand::SetFormat(DeckFormat::Unlimited));
    click(app, "Save");
    cmd(app, DeckCommand::ClearLeader);
    click(app, "Save");
    let saved = std::fs::read_to_string(mine.join("N.txt")).expect("saved");
    assert_eq!(saved.matches("// Unlimited").count(), 1, "{saved}");
    assert_eq!(saved.matches("// No Leader yet").count(), 1, "{saved}");
    assert_eq!(saved.matches("// Blackbeard").count(), 1, "{saved}");
    set_name(app, "N2");
    click(app, "Save");
    assert!(std::fs::read_to_string(mine.join("N2.txt")).expect("renamed").starts_with(notes), "a rename keeps the notes");
    set_name(app, "N3");
    click(app, "Save as copy");
    let copy = std::fs::read_to_string(mine.join("N3.txt")).expect("a copy");
    assert!(copy.starts_with(notes) && copy.matches("// Unlimited").count() == 1, "{copy}");
}

#[test]
fn a_pasted_or_opened_unlimited_list_stays_unlimited() {
    let mut fx = fixture(small(), true);
    put(&fx, "U", format!("// Unlimited\n{BLACKBEARD}").as_bytes());
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "U");
    assert_eq!(draft(app).list.format, DeckFormat::Unlimited, "opened");
    cmd(app, DeckCommand::Copy);
    cmd(app, DeckCommand::Open(None));
    assert_eq!(draft(app).list.format, DeckFormat::Standard);
    cmd(app, DeckCommand::Paste);
    assert_eq!(draft(app).list.format, DeckFormat::Unlimited, "Copy list, New deck, Paste list");
    cmd(app, DeckCommand::Open(None));
    cmd(app, DeckCommand::PasteText(format!("// Unlimited\n{BLACKBEARD}")));
    assert_eq!(draft(app).list.format, DeckFormat::Unlimited, "a list that says Unlimited");
    cmd(app, DeckCommand::Open(None));
    cmd(app, DeckCommand::SetFormat(DeckFormat::Unlimited));
    cmd(app, DeckCommand::PasteText(BLACKBEARD.to_owned()));
    assert_eq!(draft(app).list.format, DeckFormat::Unlimited, "a plain list takes the deck's format");
}

#[test]
fn a_second_leader_stays_a_card_before_and_after_a_restart() {
    let mut fx = fixture(small(), true);
    let both = format!("1xOP09-081\n1xOP09-042\n{}", "4xOP09-089\n4xOP09-095\n");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    open_with(app, &both);
    assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH), "the first Leader leads");
    assert_eq!(count_of(&draft(app).list, "OP09-042"), 1, "the second is a card");
    click(app, "Change Leader");
    assert_eq!(draft(app).list.leader, None);
    updates(app, 3);
    let before = draft(app).list;
    assert_eq!(count_of(&before, "OP09-042"), 1);
    let root = fx.root.clone();
    let _kept = crash(fx);
    let mut next = fixture(small(), true);
    let sim = next.sim.clone();
    next.app.insert_resource(DeckFolders { root, sim: Some(sim) });
    let app = &mut next.app;
    click(app, "Deck Builder");
    click(app, "Open");
    assert_eq!(draft(app).list, before, "the same after the restart: no Leader, both Leaders cards");
}

#[test]
fn the_list_offers_the_unsaved_work_of_every_run_that_ended_and_of_none_that_is_going() {
    let mut a = fixture(small(), true);
    put(&a, "Blackbeard", BLACKBEARD.as_bytes());
    put(&a, "Buggy", b"1xOP09-042\n4xOP09-056\n");
    let root = a.root.clone();
    let mut b = second_run(&a);
    {
        let app = &mut a.app;
        click(app, "Deck Builder");
        click(app, "Blackbeard");
        let fewer = card(app, "OP09-099");
        cmd(app, DeckCommand::Remove(fewer));
        updates(app, 3);
    }
    {
        let app = &mut b.app;
        click(app, "Deck Builder");
        click(app, "Buggy");
        let more = card(app, "OP09-056");
        cmd(app, DeckCommand::Remove(more));
        updates(app, 3);
        assert_eq!(unsaved_files(&root).len(), 2, "each run has a file of its own: {:?}", unsaved_files(&root));
        click(app, "Save");
        assert_eq!(unsaved_files(&root).len(), 1, "a Save clears only its own file");
        cmd(app, DeckCommand::Close);
        click(app, "Back");
        click(app, "Deck Builder");
        assert!(texts_with(app, "Unsaved changes to").is_empty(), "the first run is going: {:?}", texts(app));
    }
    let _dirs = crash(a);
    let app = &mut b.app;
    click(app, "Back");
    click(app, "Deck Builder");
    assert_eq!(texts_with(app, "Unsaved changes to Blackbeard from ").len(), 1, "{:?}", texts(app));
    assert!(!root.join("decks/mine/deleted").exists() || all_bytes(&root.join("decks/mine/deleted")).is_empty(), "nothing went to deleted/");
    click(app, "Open");
    assert_eq!(draft(app).name, "Blackbeard");
    assert_eq!(count_of(&draft(app).list, "OP09-099"), 3);
    assert_eq!(unsaved_files(&root).len(), 1, "the file is the second run's own now");
}

#[test]
fn at_most_five_offers_are_listed_newest_first_with_and_n_more() {
    let mut fx = fixture(small(), true);
    let list = DeckList::read(BLACKBEARD).0;
    let dir = fx.root.join("decks/mine/.unsaved");
    std::fs::create_dir_all(&dir).expect("the folder");
    let now = std::time::SystemTime::now();
    for n in 0..7u64 {
        let path = dir.join(format!("{}-1700000000{n:03}-1", 5000 + n));
        std::fs::write(&path, unsaved_bytes(&format!("Deck {n}"), None, &list, &[])).expect("left behind");
        let file = std::fs::OpenOptions::new().write(true).open(&path).expect("open");
        file.set_modified(now - std::time::Duration::from_secs(100 * (7 - n))).expect("a time");
    }
    let app = &mut fx.app;
    click(app, "Deck Builder");
    let offers = texts_with(app, "Unsaved changes to");
    let names: Vec<&str> = offers.iter().map(|o| o.split(" from ").next().expect("a name").trim_start_matches("Unsaved changes to ")).collect();
    assert_eq!(names, ["Deck 6", "Deck 5", "Deck 4", "Deck 3", "Deck 2"], "the newest five, newest first: {offers:?}");
    assert!(has(app, "and 2 more"));
    let count = |app: &mut App, label: &str| {
        let mut q = app.world_mut().query_filtered::<&Children, With<Button>>();
        let all: Vec<Vec<Entity>> = q.iter(app.world()).map(|c| c.to_vec()).collect();
        all.into_iter().filter(|c| c.iter().any(|&e| app.world().get::<Text>(e).is_some_and(|t| t.0 == label))).count()
    };
    assert_eq!((count(app, "Open"), count(app, "Throw away")), (5, 5), "each has Open and Throw away");
    click(app, "Throw away");
    let after = texts_with(app, "Unsaved changes to");
    assert_eq!(after.len(), 5);
    assert!(has(app, "and 1 more"), "{:?}", texts(app));
    assert_eq!(unsaved_files(&fx.root).len(), 6);
    assert_eq!(all_bytes(&fx.root.join("decks/mine/deleted")).len(), 1, "the one thrown away moved to deleted/");
}

#[test]
fn unsaved_work_on_a_deck_with_unread_lines_says_so_again_when_it_is_opened() {
    let mut fx = fixture(small(), true);
    put(&fx, "Odd", format!("{BLACKBEARD}4xOP09-O95 Laffitte\n").as_bytes());
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "Odd");
    assert!(texts_with(app, "1 line of this deck wasn't read").len() == 1, "{:?}", texts(app));
    let fewer = card(app, "OP09-099");
    cmd(app, DeckCommand::Remove(fewer));
    updates(app, 3);
    let root = fx.root.clone();
    let _kept = crash(fx);
    let mut next = fixture(small(), true);
    let sim = next.sim.clone();
    next.app.insert_resource(DeckFolders { root, sim: Some(sim) });
    let app = &mut next.app;
    click(app, "Deck Builder");
    click(app, "Open");
    assert!(texts_with(app, "1 line of this deck wasn't read").len() == 1, "{:?}", texts(app));
    click(app, "Save");
    let said = texts_with(app, "Saved as");
    assert!(said.iter().any(|t| t.contains("The original is kept in decks/mine/deleted/")), "{said:?}");
}

#[test]
fn a_screenshot_run_writes_nothing_in_any_of_its_modes() {
    for mode in 0..4 {
        let mut fx = fixture(small(), true);
        put(&fx, "BB", BLACKBEARD.as_bytes());
        let list = DeckList::read(BLACKBEARD).0;
        let dir = fx.root.join("decks/mine/.unsaved");
        std::fs::create_dir_all(&dir).expect("the folder");
        std::fs::write(dir.join("4242-1700000000000-1"), unsaved_bytes("Earlier", None, &list, &[])).expect("left behind");
        fx.app.insert_resource(optcg_app::NoWrites);
        let before = files_under(&fx.root);
        let app = &mut fx.app;
        click(app, "Deck Builder");
        match mode {
            0 => {
                click(app, "Open");
                click(app, "Throw away");
            }
            1 => {
                click(app, "New deck");
                cmd(app, DeckCommand::PasteText(BLACKBEARD.to_owned()));
                click(app, "Save");
            }
            2 => {
                click(app, "BB");
                let fewer = card(app, "OP09-099");
                cmd(app, DeckCommand::Remove(fewer));
                set_name(app, "BB2");
                click(app, "Save");
                cmd(app, DeckCommand::Close);
                updates(app, 5);
            }
            _ => {
                click(app, "BB");
                click(app, "Delete");
                click(app, "Delete deck");
                cmd(app, DeckCommand::Copy);
            }
        }
        updates(app, 8);
        assert_eq!(files_under(&fx.root), before, "mode {mode}: the folder is as it was");
    }
}

#[test]
fn while_a_question_is_up_clicks_reach_only_the_question_the_second_half_of_a_double_click_included() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    pickable(app);
    updates(app, 4);
    let other = "1xOP09-081\n4xOP09-089\n";
    clipboard(app, other);
    cmd(app, DeckCommand::Paste);
    updates(app, 4);
    assert!(button(app, "Replace deck").is_some(), "{:?}", texts(app));
    let before = draft(app).list;
    let c = card(app, "OP09-084");
    let cell = deck_cards(app).into_iter().find(|(_, x)| *x == c).expect("in the deck").0;
    let at = rect(app, cell).center();
    mouse(app, at, PointerAction::Move { delta: Vec2::ZERO });
    click_at(app, at);
    assert_eq!(draft(app).list, before, "a click on a card behind the question does nothing");
    assert!(button(app, "Replace deck").is_some(), "and the question is still there");

    let yes = button(app, "Replace deck").expect("the button");
    let at = rect(app, yes).center();
    mouse(app, at, PointerAction::Move { delta: Vec2::ZERO });
    click_at(app, at);
    click_at(app, at);
    let expected = DeckList::read(other).0;
    assert_eq!(draft(app).list.cards, expected.cards, "the second click of a double click on Replace deck changes nothing");
    updates(app, 4);
    cmd(app, DeckCommand::Open(None));
    blackbeard(app);
    updates(app, 4);
    clipboard(app, other);
    cmd(app, DeckCommand::Paste);
    updates(app, 4);
    let yes = button(app, "Replace deck").expect("the button");
    let at = rect(app, yes).center();
    mouse(app, at, PointerAction::Move { delta: Vec2::ZERO });
    app.world_mut().trigger(Activate { entity: yes });
    updates(app, 2);
    let behind = deck_cards(app).into_iter().next().expect("a card of the deck").0;
    let held = draft(app).list;
    app.world_mut().trigger(Activate { entity: behind });
    updates(app, 3);
    assert_eq!(draft(app).list, held, "a card clicked where the answer was, at once, isn't taken");
}

#[test]
fn more_problems_than_fit_say_and_n_more_and_the_band_scrolls() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    assert!(texts(app).iter().all(|t| !t.starts_with("and ") || !t.ends_with(" more")), "a deck with few problems says nothing");
    let buggy = card(app, "OP09-042");
    cmd(app, DeckCommand::SetLeader(buggy));
    updates(app, 6);
    let band = one_of::<optcg_app::ProblemBand>(app);
    let band_rect = rect(app, band);
    let mut q = app.world_mut().query_filtered::<Entity, With<ProblemChip>>();
    let chips: Vec<Entity> = q.iter(app.world()).collect();
    let hidden = chips.iter().filter(|&&c| rect(app, c).min.y >= band_rect.max.y - 0.5).count();
    assert!(hidden > 0 && chips.len() > hidden, "{} chips, {hidden} below: the band is two lines high", chips.len());
    let more = texts_with(app, "and ");
    let more: Vec<String> = more.into_iter().filter(|t| t.ends_with(" more")).collect();
    assert_eq!(more, [format!("and {hidden} more")], "its last line says how many are below");
    let node = app.world().get::<ComputedNode>(band).expect("laid out");
    assert!(node.content_size().y > node.size().y, "there is more in it than shows: it scrolls");
    assert!(app.world().get::<bevy::ui_widgets::ScrollArea>(band).is_some());
}

#[test]
fn an_empty_clipboard_says_so_in_one_line_and_changes_nothing() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    blackbeard(app);
    let before = draft(app);
    app.world_mut().resource_mut::<ListPad>().0 = None;
    cmd(app, DeckCommand::Paste);
    assert_eq!(dialog_words(app).first().map(String::as_str), Some("Nothing was pasted: the clipboard has no text."));
    assert_eq!(draft(app), before, "the deck is as it was");
    click(app, "OK");
    clipboard(app, "");
    cmd(app, DeckCommand::Paste);
    assert_eq!(dialog_words(app).first().map(String::as_str), Some("Nothing was pasted: the clipboard has no text."));
    assert_eq!(draft(app), before);
}

#[test]
fn a_box_refuses_a_pasted_list_with_line_breaks() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    new_deck_with_leader(app, TEACH);
    let search_box = focus_on::<SearchBox>(app);
    app.world_mut().get_mut::<EditableText>(search_box).expect("the box").queue_edit(bevy::text::TextEdit::Insert("OP09\nOP10".into()));
    updates(app, 3);
    assert!(!box_text::<SearchBox>(app).contains('\n'), "{:?}", box_text::<SearchBox>(app));
}

/// What was on the Mac's clipboard goes back when this is dropped, however the test ends.
struct PutBack(bevy::clipboard::Clipboard, Option<String>);

impl Drop for PutBack {
    fn drop(&mut self) {
        if let Some(old) = self.1.take() {
            let _ = self.0.set_text(old);
        }
    }
}

/// Run by hand, once: `cargo test --release -p optcg_app --test deck_screen -- --ignored the_real_clipboard`.
#[test]
#[ignore = "puts lists on the Mac's real clipboard and reads them back; what was there is put back"]
fn the_real_clipboard_carries_copy_list_and_paste_list_and_keys_in_a_box_keep_their_words() {
    let mut real = bevy::clipboard::Clipboard::default();
    let old = match real.fetch_text().poll_result() {
        Some(Ok(text)) => text,
        other => panic!("the clipboard has no text on it, and so can't be put back: {other:?}. Copy some text first."),
    };
    let mut guard = PutBack(bevy::clipboard::Clipboard::default(), Some(old));
    let mut fx = fixture(small(), true);
    let app = &mut fx.app;
    app.world_mut().remove_resource::<ListPad>();
    app.world_mut().remove_resource::<BoxesStayOffTheClipboard>();
    let on_real = |real: &mut bevy::clipboard::Clipboard| real.fetch_text().poll_result().expect("ready").expect("text");
    click(app, "Deck Builder");
    cmd(app, DeckCommand::Open(None));
    cmd(app, DeckCommand::PasteText(BLACKBEARD.to_owned()));
    cmd(app, DeckCommand::Copy);
    assert_eq!(on_real(&mut real), optcg_play::decks::list_text(&draft(app).list), "Copy list reached the Mac's clipboard");

    guard.0.set_text(BLACKBEARD.to_owned()).expect("a list from another program");
    cmd(app, DeckCommand::Open(None));
    cmd(app, DeckCommand::Paste);
    assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH), "Paste list read it");

    for in_name in [false, true] {
        cmd(app, DeckCommand::Open(None));
        let e = if in_name { focus_on::<NameBox>(app) } else { focus_on::<SearchBox>(app) };
        let before = app.world().get::<EditableText>(e).expect("the box").value().to_string();
        chord(app, KeyCode::KeyV, "v");
        updates(app, 4);
        let after = app.world().get::<EditableText>(e).expect("the box").value().to_string();
        assert_eq!(after, before, "the box (name: {in_name}) takes none of the list");
        assert_eq!(draft(app).list.leader.as_deref(), Some(TEACH), "the deck does");
    }

    cmd(app, DeckCommand::Open(None));
    cmd(app, DeckCommand::PasteText(BLACKBEARD.to_owned()));
    focus_on::<SearchBox>(app);
    guard.0.set_text("before".to_owned()).expect("text");
    chord(app, KeyCode::KeyC, "c");
    assert_eq!(on_real(&mut real), draft(app).list.copy_text(), "Cmd+C copies the list when no text is marked");
    for c in ["a", "b", "c"] {
        type_char(app, KeyCode::KeyA, c);
    }
    chord(app, KeyCode::KeyA, "a");
    chord(app, KeyCode::KeyC, "c");
    assert_eq!(on_real(&mut real), "abc", "with text marked in the box Cmd+C copies that");

    guard.0.set_text(String::new()).expect("an empty clipboard");
    let before = draft(app);
    cmd(app, DeckCommand::Paste);
    assert_eq!(dialog_words(app).first().map(String::as_str), Some("Nothing was pasted: the clipboard has no text."));
    assert_eq!(draft(app), before);
}

// ---- the third review ---------------------------------------------------------------------------------

#[test]
fn the_text_boxes_of_the_test_app_never_reach_the_clipboard() {
    let mut fx = fixture(small(), false);
    let app = &mut fx.app;
    new_deck_with_leader(app, TEACH);
    let search_box = focus_on::<SearchBox>(app);
    let mut text = app.world_mut().get_mut::<EditableText>(search_box).expect("the box");
    for edit in [
        bevy::text::TextEdit::Insert("abc".into()),
        bevy::text::TextEdit::SelectAll,
        bevy::text::TextEdit::Copy,
        bevy::text::TextEdit::Cut,
        bevy::text::TextEdit::Paste,
    ] {
        text.queue_edit(edit);
    }
    updates(app, 3);
    assert_eq!(box_text::<SearchBox>(app), "abc", "a cut took nothing out and a paste put nothing in: no box touched a clipboard");
    let text = app.world().get::<EditableText>(search_box).expect("the box");
    assert!(text.pending_edits.is_empty() && text.pending_paste.is_none());
}

#[test]
fn a_file_with_old_mac_line_ends_and_a_note_keeps_its_cards_through_a_save_on_the_screen() {
    let mut fx = fixture(small(), true);
    let text = format!("// locals\n{BLACKBEARD}").replace('\n', "\r");
    put(&fx, "N", text.as_bytes());
    let mine = mine_of(&fx);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "N");
    assert!(texts(app).iter().any(|t| t == "50/50 Legal"), "it opens as a legal deck");
    let fewer = card(app, "OP09-099");
    cmd(app, DeckCommand::Remove(fewer));
    click(app, "Save");
    let saved = std::fs::read_to_string(mine.join("N.txt")).expect("saved");
    assert!(saved.starts_with("// locals\n") && !saved.contains('\r'), "{saved:?}");
    cmd(app, DeckCommand::Close);
    click(app, "N");
    assert!(texts(app).iter().any(|t| t.starts_with("49/50")), "49 cards, not 99: {:?}", texts(app));
    assert_eq!(draft(app).list.cards.iter().map(|(_, n)| u32::from(*n)).sum::<u32>(), 49, "49 cards besides the Leader, not 99");
}

#[test]
fn the_app_notices_within_a_second_that_its_unsaved_folder_or_lock_has_gone_and_says_when_it_cant_write_again() {
    use std::os::unix::fs::PermissionsExt;
    let mut a = fixture(small(), true);
    put(&a, "A", BLACKBEARD.as_bytes());
    let root = a.root.clone();
    let mine = mine_of(&a);
    {
        let app = &mut a.app;
        click(app, "Deck Builder");
        click(app, "A");
        let fewer = card(app, "OP09-099");
        cmd(app, DeckCommand::Remove(fewer));
        updates(app, 3);
        assert_eq!(unsaved_files(&root).len(), 1);
        std::fs::remove_dir_all(mine.join(".unsaved")).expect("the folder goes");
        updates(app, 12);
        assert_eq!(unsaved_files(&root).len(), 1, "the file is written again within a second");
        assert!(texts_with(app, "Your changes can't be kept safe").is_empty());

        let lock = std::fs::read_dir(mine.join(".unsaved")).expect("folder").flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == "lock")).expect("a lock");
        std::fs::remove_file(&lock).expect("the lock file goes");
        updates(app, 12);
    }
    let mut b = second_run(&a);
    {
        let app = &mut b.app;
        click(app, "Deck Builder");
        assert!(texts_with(app, "Unsaved changes to").is_empty(), "the first run holds a lock again: {:?}", texts(app));
        assert_eq!(unsaved_files(&root).len(), 1, "one file, not two: the old one was taken away");
    }
    {
        let app = &mut a.app;
        std::fs::remove_dir_all(mine.join(".unsaved")).expect("the folder goes again");
        std::fs::set_permissions(&mine, std::fs::Permissions::from_mode(0o555)).expect("read only");
        updates(app, 12);
        let said = texts_with(app, "Your changes can't be kept safe right now: ");
        std::fs::set_permissions(&mine, std::fs::Permissions::from_mode(0o755)).expect("writable again");
        assert_eq!(said.len(), 1, "{:?}", texts(app));
        updates(app, 12);
        assert!(texts_with(app, "Your changes can't be kept safe").is_empty(), "the line goes when it can write again");
        assert_eq!(unsaved_files(&root).len(), 1);
    }
}

#[test]
fn unsaved_work_the_saved_deck_already_holds_isnt_offered_and_one_that_cant_be_read_is_named() {
    use std::os::unix::fs::PermissionsExt;
    let mut fx = fixture(small(), true);
    put(&fx, "BB", BLACKBEARD.as_bytes());
    let list = DeckList::read(BLACKBEARD).0;
    let held = optcg_play::decks::Held { name: "BB".into(), bytes: BLACKBEARD.as_bytes().to_vec(), complete: true };
    let dir = fx.root.join("decks/mine/.unsaved");
    std::fs::create_dir_all(&dir).expect("folder");
    std::fs::write(dir.join("4242-1700000000000-1"), unsaved_bytes("BB", Some(&held), &list, &[])).expect("the same as the file");
    std::fs::write(dir.join("4243-1700000000000-1"), unsaved_bytes("Other", None, &list, &[])).expect("a real one");
    std::fs::write(dir.join("4244-1700000000000-1"), unsaved_bytes("Hidden", None, &list, &[])).expect("one nobody can read");
    std::fs::set_permissions(dir.join("4244-1700000000000-1"), std::fs::Permissions::from_mode(0o000)).expect("chmod");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    let offers = texts_with(app, "Unsaved changes to");
    let said = texts_with(app, "The unsaved changes in decks/mine/.unsaved/4244-1700000000000-1 can't be read:");
    std::fs::set_permissions(dir.join("4244-1700000000000-1"), std::fs::Permissions::from_mode(0o644)).expect("chmod back");
    assert_eq!(offers.len(), 1, "{offers:?}");
    assert!(offers[0].starts_with("Unsaved changes to Other from "), "{offers:?}");
    assert_eq!(said.len(), 1, "named with its file and why: {:?}", texts(app));
    assert!(!dir.join("4242-1700000000000-1").exists(), "the one that held nothing new is removed");
}

#[test]
fn two_quick_clicks_on_throw_away_throw_away_one_offer() {
    let mut fx = fixture(small(), true);
    let list = DeckList::read(BLACKBEARD).0;
    let dir = fx.root.join("decks/mine/.unsaved");
    std::fs::create_dir_all(&dir).expect("folder");
    let now = std::time::SystemTime::now();
    for (n, name) in ["A", "B", "C"].into_iter().enumerate() {
        let path = dir.join(format!("{}-1700000000000-1", 5000 + n));
        std::fs::write(&path, unsaved_bytes(name, None, &list, &[])).expect("left behind");
        std::fs::OpenOptions::new().write(true).open(&path).expect("open").set_modified(now - std::time::Duration::from_secs(100 * (3 - n as u64))).expect("time");
    }
    let app = &mut fx.app;
    click(app, "Deck Builder");
    pickable(app);
    updates(app, 4);
    let first = button(app, "Throw away").expect("a button");
    let at = rect(app, first).center();
    mouse(app, at, PointerAction::Move { delta: Vec2::ZERO });
    click_at(app, at);
    click_at(app, at);
    assert_eq!(all_bytes(&fx.root.join("decks/mine/deleted")).len(), 1, "one thrown away, not two");
    assert_eq!(texts_with(app, "Unsaved changes to").len(), 2);
}

#[test]
fn the_delete_question_names_the_files_as_they_will_be_called() {
    let mut fx = fixture(small(), true);
    let list = DeckList::read(BLACKBEARD).0;
    optcg_play::decks::save_deck(&fx.root, "Gone", &list, false).expect("saved");
    let deleted = fx.root.join("decks/mine/deleted");
    std::fs::create_dir_all(&deleted).expect("deleted");
    std::fs::write(deleted.join("Gone.txt"), "old").expect("an earlier one");
    std::fs::write(deleted.join("Gone (unsaved).txt"), "old").expect("an earlier one");
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "Gone");
    let fewer = card(app, "OP09-099");
    cmd(app, DeckCommand::Remove(fewer));
    click(app, "Delete");
    let asked = dialog_words(app).join(" ");
    assert!(asked.contains("deleted/Gone-2.txt") && asked.contains("deleted/Gone (unsaved)-2.txt"), "{asked}");
    click(app, "Delete deck");
    assert!(deleted.join("Gone-2.txt").is_file() && deleted.join("Gone (unsaved)-2.txt").is_file());
}

#[test]
fn a_rename_onto_another_deck_after_an_outside_change_names_both_on_the_screen() {
    let mut fx = fixture(small(), true);
    put(&fx, "X", BLACKBEARD.as_bytes());
    put(&fx, "Y", b"1xOP09-042\n4xOP09-056\n");
    let mine = mine_of(&fx);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    click(app, "X");
    let fewer = card(app, "OP09-099");
    cmd(app, DeckCommand::Remove(fewer));
    set_name(app, "Y");
    std::fs::write(mine.join("X.txt"), "1xOP09-081\n").expect("changed outside");
    click(app, "Save");
    let asked = dialog_words(app);
    assert_eq!(asked.first().map(String::as_str), Some("X was changed outside this app, and a deck named Y is already saved."), "{asked:?}");
    assert!(asked.iter().any(|w| w.contains("Replace both")), "{asked:?}");
    click(app, "Replace");
    assert_eq!(txt_names(&mine), ["Y"]);
    let kept = all_bytes(&mine.join("deleted"));
    assert!(kept.contains(&b"1xOP09-081\n".to_vec()) && kept.contains(&b"1xOP09-042\n4xOP09-056\n".to_vec()), "both old files are kept");
}

#[test]
fn a_deck_of_mine_named_like_a_training_deck_and_one_with_a_big_extension_can_be_deleted() {
    let mut fx = fixture(small(), true);
    put(&fx, "rocks", BLACKBEARD.as_bytes());
    std::fs::write(mine_of(&fx).join("BIG.TXT"), BLACKBEARD).expect("a big extension");
    let mine = mine_of(&fx);
    let app = &mut fx.app;
    click(app, "Deck Builder");
    cmd(app, DeckCommand::Open(Some("rocks".into())));
    assert_eq!(draft(app).name, "rocks");
    click(app, "Delete");
    click(app, "Delete deck");
    assert!(!mine.join("rocks.txt").exists() && mine.join("deleted/rocks.txt").is_file());
    assert!(fx.root.join("decks/rocks.txt").is_file(), "the training deck stays");
    click(app, "BIG");
    click(app, "Delete");
    click(app, "Delete deck");
    assert!(mine.join("deleted/BIG.txt").is_file() && !mine.join("BIG.TXT").exists());
}

// ---- the storm ---------------------------------------------------------------------------------------

struct Storm(u64);

impl Storm {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// A deck list as the files hold it: its format, its Leader and its cards that have copies, sorted.
type Canon = (DeckFormat, Option<String>, Vec<(String, u8)>);

fn canon(list: &DeckList) -> Canon {
    let mut cards: Vec<(String, u8)> = list.cards.iter().filter(|(_, n)| *n > 0).cloned().collect();
    cards.sort();
    (list.format, list.leader.clone(), cards)
}

/// Every list in `decks/mine`, in `decks/mine/.unsaved` and in `deleted/`.
fn lists_on_disk(root: &Path, db: &CardDb) -> Vec<Canon> {
    let mine = root.join("decks/mine");
    let mut found = Vec::new();
    for dir in [mine.clone(), mine.join(".unsaved"), mine.join("deleted")] {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if entry.path().is_file() && !name.starts_with('.') || entry.path().is_file() && entry.path().parent().is_some_and(|p| p.ends_with(".unsaved")) && !name.ends_with(".lock") && !name.starts_with(".tmp") && !name.ends_with(".tmp") {
                let bytes = std::fs::read(entry.path()).expect("a file");
                found.push(canon(&optcg_play::decks::read_bytes(&bytes, db).0));
            }
        }
    }
    found
}

/// A file written from outside: a note, two cards, a DON!! line, with any line ends, and a byte
/// order mark at times.
fn outside_file(storm: &mut Storm) -> String {
    let end = ["\n", "\r\n", "\r"][storm.below(3)];
    let mut text = format!("// outside\n1xOP09-042\n{}xOP09-056\nDON!! x{}\n", 1 + storm.below(4), 1 + storm.below(9)).replace('\n', end);
    if storm.below(4) == 0 {
        text.insert(0, '\u{feff}');
    }
    text
}

/// What the storm is about to destroy from outside is no longer owed: the list in that file.
fn release_victim(path: &Path, db: &CardDb, kept: &mut Vec<Canon>) {
    if let Ok(bytes) = std::fs::read(path) {
        let victim = canon(&optcg_play::decks::read_bytes(&bytes, db).0);
        kept.retain(|l| *l != victim);
    }
}

fn new_run(root: &Path) -> Fixture {
    let mut run = fixture(small(), true);
    let sim = run.sim.clone();
    run.app.insert_resource(DeckFolders { root: root.to_owned(), sim: Some(sim) });
    click(&mut run.app, "Deck Builder");
    run
}

/// Save, which says Saved when there is nothing to save.
fn save_click(app: &mut App) {
    let label = if button(app, "Save").is_some() { "Save" } else { "Saved" };
    click(app, label);
}

fn some_button(app: &mut App, labels: &[&str], storm: &mut Storm) -> bool {
    let present: Vec<&&str> = labels.iter().filter(|l| button(app, l).is_some()).collect();
    if present.is_empty() {
        return false;
    }
    let label = *present[storm.below(present.len())];
    click(app, label);
    true
}

#[test]
fn three_thousand_random_steps_on_the_screen_lose_no_deck() {
    const LEADERS: [&str; 2] = ["OP09-081", "OP09-042"];
    const POOL: [&str; 6] = ["OP09-089", "OP09-095", "OP11-083", "OP09-056", "OP09-099", "OP09-096"];
    const NAMES: [&str; 5] = ["a", "B", "\u{c9}lan", "\u{e9}lan", "rocks"];
    let mut storm = Storm(0x2545_f491_4f6c_dd1d);
    let mut first = fixture(small(), true);
    click(&mut first.app, "Deck Builder");
    let root = first.root.clone();
    let db = first.app.world().resource::<Library>().db.clone();
    let mut runs: [Option<Fixture>; 2] = [Some(first), None];
    let mut spare: Vec<[TempDir; 3]> = Vec::new();
    let mut kept: Vec<Canon> = Vec::new();
    let mut trail: Vec<String> = Vec::new();
    let mut counts = std::collections::BTreeMap::<&str, u32>::new();
    let mut note = |what: &'static str| *counts.entry(what).or_default() += 1;
    for step in 0..3000 {
        let which = storm.below(2);
        if runs[which].is_none() {
            runs[which] = Some(new_run(&root));
            note("a run starts");
        }
        let op = storm.below(24);
        if storm.below(40) == 0 {
            let dir = root.join("decks/mine/.unsaved");
            if storm.below(2) == 0 {
                let _ = std::fs::remove_dir_all(&dir);
                note("the folder vanished");
            } else {
                for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                    if entry.path().extension().is_some_and(|e| e == "lock") {
                        let _ = std::fs::remove_file(entry.path());
                    }
                }
                note("the locks vanished");
            }
            let on_disk = lists_on_disk(&root, &db);
            kept.retain(|l| on_disk.contains(l));
            for run in runs.iter_mut().flatten() {
                updates(&mut run.app, 8);
            }
        }
        let fx = runs[which].as_mut().expect("a run");
        let app = &mut fx.app;
        let asking = !dialog_words(app).is_empty();
        let in_builder = on_builder(app);
        trail.push(format!("{step}: run {which} op {op} asking {asking} builder {in_builder} draft {:?}", canon(&draft(app).list)));
        if asking {
            let before = draft(app);
            let leaving = button(app, "Leave").is_some();
            if some_button(app, &["Replace deck", "Keep my deck", "Delete deck", "Keep deck", "Leave", "Keep editing", "Replace", "Save as copy", "Cancel", "OK"], &mut storm)
                && leaving
                && draft(app) == before
                && !on_builder(app)
            {
                kept.retain(|l| *l != canon(&before.list));
                note("left without saving");
            }
        } else if !in_builder {
            match op {
                0..=2 => click(app, "New deck"),
                3..=7 => {
                    let mut names: Vec<String> = txt_names(&root.join("decks/mine"));
                    names.push("rocks".to_owned());
                    let name = names[storm.below(names.len())].clone();
                    cmd(app, DeckCommand::Open(Some(name)));
                }
                8 | 9 => {
                    if button(app, "Open").is_some() {
                        click(app, "Open");
                        let now = draft(app);
                        if !now.saved {
                            kept.retain(|l| *l != canon(&now.list));
                            note("an offer opened");
                        }
                    }
                }
                10 => {
                    let offered = optcg_play::decks::offered_unsaved(&root, &db);
                    if let Some(first) = offered.first()
                        && button(app, "Throw away").is_some()
                    {
                        let list = canon(&first.list);
                        click(app, "Throw away");
                        kept.push(list);
                        note("thrown away");
                    }
                }
                11 => {
                    click(app, "Back");
                    click(app, "Deck Builder");
                }
                12 | 13 => {
                    let mine = root.join("decks/mine");
                    std::fs::create_dir_all(&mine).expect("mine");
                    let name = NAMES[storm.below(NAMES.len() - 1)];
                    release_victim(&mine.join(format!("{name}.txt")), &db, &mut kept);
                    std::fs::write(mine.join(format!("{name}.txt")), outside_file(&mut storm)).expect("outside");
                    click(app, "Back");
                    click(app, "Deck Builder");
                }
                14 => {
                    let names = txt_names(&root.join("decks/mine"));
                    if !names.is_empty() {
                        let path = root.join(format!("decks/mine/{}.txt", names[storm.below(names.len())]));
                        release_victim(&path, &db, &mut kept);
                        let _ = std::fs::remove_file(path);
                    }
                    click(app, "Back");
                    click(app, "Deck Builder");
                }
                _ => {
                    if storm.below(3) == 0 {
                        let mut fx = runs[which].take().expect("a run");
                        let unsaved = !draft(&fx.app).saved && on_builder(&mut fx.app);
                        let list = canon(&draft(&fx.app).list);
                        spare.push(crash(fx));
                        if unsaved {
                            kept.push(list);
                        }
                        note("a run crashed");
                    }
                }
            }
        } else {
            let card_of = |app: &App, storm: &mut Storm| {
                let id = POOL[storm.below(POOL.len())];
                db_of(app).idx(id).expect("a card")
            };
            match op {
                0..=5 => {
                    let c = card_of(app, &mut storm);
                    cmd(app, DeckCommand::Add(c));
                }
                6 | 7 => {
                    let c = card_of(app, &mut storm);
                    cmd(app, DeckCommand::AddMany(c));
                }
                8 | 9 => {
                    let c = card_of(app, &mut storm);
                    cmd(app, DeckCommand::Remove(c));
                }
                10 => {
                    let c = card_of(app, &mut storm);
                    cmd(app, DeckCommand::RemoveAll(c));
                }
                11 => {
                    let leader = db_of(app).idx(LEADERS[storm.below(2)]).expect("a leader");
                    cmd(app, DeckCommand::SetLeader(leader));
                }
                12 => cmd(app, DeckCommand::ClearLeader),
                13 => cmd(app, DeckCommand::Undo),
                14 => cmd(app, DeckCommand::SetFormat(if storm.below(2) == 0 { DeckFormat::Unlimited } else { DeckFormat::Standard })),
                15 => {
                    let mut text = String::new();
                    if storm.below(3) == 0 {
                        text += "// Unlimited\n";
                    }
                    text += &format!("1x{}\n", LEADERS[storm.below(2)]);
                    for id in POOL.iter().take(1 + storm.below(POOL.len())) {
                        text += &format!("{}x{id}\n", 1 + storm.below(4));
                    }
                    clipboard(app, &text);
                    cmd(app, DeckCommand::Paste);
                    note("a paste");
                }
                16 => {
                    let current = draft(app).name;
                    let flipped: String = current.chars().map(|c| if c.is_lowercase() { c.to_uppercase().next().unwrap_or(c) } else { c.to_lowercase().next().unwrap_or(c) }).collect();
                    let name = if storm.below(3) == 0 { flipped } else { NAMES[storm.below(NAMES.len() - 1)].to_owned() };
                    set_name(app, &name);
                    save_click(app);
                    if name != current && name.to_lowercase() == current.to_lowercase() {
                        note("a case-only rename");
                    }
                }
                17 => {
                    save_click(app);
                }
                18 => {
                    if button(app, "Save as copy").is_some() {
                        click(app, "Save as copy");
                    }
                }
                19 => {
                    if button(app, "Delete").is_some() {
                        let before = draft(app);
                        click(app, "Delete");
                        if storm.below(3) == 0 {
                            click(app, "Keep deck");
                        } else {
                            click(app, "Delete deck");
                            if !on_builder(app) {
                                note("a delete");
                                if !before.saved {
                                    note("a delete with unsaved changes");
                                    let now = lists_on_disk(&root, &db);
                                    assert!(now.contains(&canon(&before.list)), "step {step}: the unsaved changes are kept");
                                }
                            }
                        }
                    }
                }
                20 => {
                    let name = draft(app).name;
                    let mine = root.join("decks/mine");
                    let path = mine.join(format!("{name}.txt"));
                    if path.is_file() {
                        let outside = outside_file(&mut storm);
                        release_victim(&path, &db, &mut kept);
                        std::fs::write(&path, &outside).expect("outside");
                        let ext = canon(&optcg_play::decks::read_bytes(outside.as_bytes(), &db).0);
                        save_click(app);
                        for _ in 0..3 {
                            if !some_button(app, &["Replace"], &mut storm) {
                                break;
                            }
                        }
                        let now = lists_on_disk(&root, &db);
                        assert!(now.contains(&ext), "step {step}: the file that was changed outside is still somewhere");
                        note("an outside change, then a save");
                    }
                }
                21 | 22 => {
                    cmd(app, DeckCommand::Close);
                }
                _ => {
                    if storm.below(2) == 0 {
                        let fx = runs[which].take().expect("a run");
                        let unsaved = !draft(&fx.app).saved;
                        let list = canon(&draft(&fx.app).list);
                        spare.push(crash(fx));
                        if unsaved {
                            kept.push(list);
                            note("a run crashed with unsaved changes");
                        }
                    }
                }
            }
        }
        let on_disk = lists_on_disk(&root, &db);
        for run in runs.iter_mut().flatten() {
            let now = draft(&run.app);
            if on_builder(&mut run.app) && !now.saved && (now.list.leader.is_some() || now.list.cards.iter().any(|(_, n)| *n > 0)) {
                assert!(on_disk.contains(&canon(&now.list)), "step {step}: unsaved changes {:?} aren't on disk; {:#?}", canon(&now.list), &trail[trail.len().saturating_sub(8)..]);
            }
        }
        for list in &kept {
            assert!(on_disk.contains(list), "step {step}: a list that was on screen when its run ended isn't on disk: {list:?}; {:#?}", &trail[trail.len().saturating_sub(8)..]);
        }
    }
    println!("{counts:?}");
    for (what, least) in [
        ("a delete with unsaved changes", 5),
        ("a run crashed with unsaved changes", 10),
        ("an offer opened", 5),
        ("an outside change, then a save", 10),
        ("a paste", 50),
        ("the folder vanished", 5),
        ("the locks vanished", 5),
        ("a case-only rename", 5),
    ] {
        assert!(counts.get(what).copied().unwrap_or(0) >= least, "{what} came up too seldom: {counts:?}");
    }
}

fn db_of(app: &App) -> std::sync::Arc<CardDb> {
    db(app)
}
