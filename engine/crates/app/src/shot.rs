//! Screenshot mode: rocks (me, Player 1, I go first) against buggy_user unless `--mine` and
//! `--bots` say otherwise, N moves in, saved as a PNG, then the process ends itself with exit code
//! 0 (1 for a shot that failed, at any stage), once the game's temp folder is gone and without waiting for the
//! renderer to shut down. `--start-screen` shoots
//! the start page instead, `--vs-ai` the Play vs AI page (`--open-dropdown` opens a list) and `--past-games` the list of past games. `--tools` and `--log` open the tools menu and the Log. `--put-back`, `--effect-step`, `--trigger`, `--activate`, `--tray`, `--bot-effect`, `--hand`,
//! `--bot-hand`, `--many-picks`, `--attack`, `--don`, `--cost-don` and `--trash-cards` play on
//! until each of the positions they name holds (`Until`). `--many-picks` then selects the cards, `--drag` holds
//! a put-back card mid-drag, `--trash` opens the trash look, `--scroll-trash` scrolls it
//! to its end and `--hide` tucks the pop-up window into its bar. `--replay FILE` opens that
//! saved game's replay instead of a game, `--at N` goes to its move N, and the file is only read.
//!
//! The shot is drawn into an off-screen image, not the window, so it works with the screen locked
//! or asleep, when a window is never presented. The image is the window's size in points at the
//! pixel scale of a Retina window (2560×1600 for 1280×800), so the layout is what the window
//! showed.

use std::path::{Path, PathBuf};

use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::image::TextureFormatPixelInfo;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::gpu_readback::{ReadbackComplete, ReadbackOnce};
use bevy::asset::RenderAssetUsages;
use bevy::render::render_resource::{Extent3d, TextureDimension};
use optcg_core::Seat;
use optcg_core::rng::Rng;
use optcg_play::session::{First, GameSetup, Waiting};

use crate::art::CardArt;
use crate::commands::AtRandom;
use crate::deck_screen::DeckCommand;
use crate::driver::BotSpeed;
use crate::dropdown::OpenDropdown;
use crate::picks::{StartForm, deck_named, random_deck};
use crate::{Library, Play, PopUpCards, Screen, ShotSpec, StartNotice, UiCommand, Until, Whose};

/// Frames drawn before the shot, so the layout and the pictures settle.
const SETTLE_FRAMES: u32 = 20;
/// The least seconds from the app's start to the shot: with no window to wait on a display, frames
/// come faster than the render pipelines compile, and a shot after 20 of them is blank.
const SETTLE_SECS: f32 = 2.5;
/// The most frames the shot waits for pictures still loading.
const MAX_FRAMES: u32 = 600;

/// The GPU's row alignment when it copies a texture into a buffer, in bytes.
const ROW_ALIGNMENT: usize = 256;

/// The pixels per point of a shot: a Retina window's.
const SHOT_SCALE: f32 = 2.0;

/// The image a shot is drawn into.
#[derive(Resource)]
struct ShotTarget(Handle<Image>, UVec2);

/// The camera of a shot, drawing into an image `size` points across at `SHOT_SCALE`.
pub(crate) fn camera(commands: &mut Commands, images: &mut Assets<Image>, size: (u32, u32)) {
    let pixels = (UVec2::new(size.0, size.1).as_vec2() * SHOT_SCALE).as_uvec2();
    let mut image = Image::new_target_texture(
        pixels.x,
        pixels.y,
        TextureFormat::Rgba8UnormSrgb,
        None,
    );
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let handle = images.add(image);
    commands.spawn((
        Camera2d,
        RenderTarget::Image(ImageRenderTarget {
            handle: handle.clone(),
            scale_factor: SHOT_SCALE,
        }),
        bevy::ui::IsDefaultUiCamera,
    ));
    commands.insert_resource(ShotTarget(handle, pixels));
}

/// The rows of a read-back texture, `bytes_per_row` unpadded bytes each, as the GPU hands them
/// over: every row ends in padding up to the next 256 bytes. `None` when `data` is shorter than
/// `height` such rows, which a picture can't be made of.
fn unpad_rows(data: &[u8], bytes_per_row: usize, height: usize) -> Option<Vec<u8>> {
    let padded = bytes_per_row.next_multiple_of(ROW_ALIGNMENT);
    let last = height.checked_sub(1)? * padded + bytes_per_row;
    if data.len() < last {
        return None;
    }
    let mut rows = Vec::with_capacity(bytes_per_row * height);
    for y in 0..height {
        rows.extend_from_slice(&data[y * padded..y * padded + bytes_per_row]);
    }
    Some(rows)
}

/// Ends the process with `code` once the shot's temp folder `dir` is gone, without waiting for the
/// render thread to shut down: it can hang there with the picture already saved.
fn end(dir: Option<&Path>, code: i32) -> ! {
    if let Some(dir) = dir {
        let _ = std::fs::remove_dir_all(dir);
    }
    std::process::exit(code)
}

/// Whether every pixel of `image` is the same: a window that was never drawn, or a blank board.
fn is_flat(image: &Image) -> bool {
    let (Some(data), Some(size)) = (image.data.as_deref(), image.texture_descriptor.format.pixel_size().ok())
    else {
        return true;
    };
    let mut pixels = data.chunks_exact(size);
    let Some(first) = pixels.next() else { return true };
    pixels.all(|p| p == first)
}

#[derive(Resource)]
pub(crate) struct Shot {
    spec: ShotSpec,
    seed: u64,
    /// The temp folder the shot's game is saved in, removed when the shot ends.
    dir: Option<PathBuf>,
    stage: Stage,
}

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Begin,
    /// A replay was asked to open.
    Opening,
    /// A replay's move was asked for.
    Moving,
    /// Play vs AI is opening, and gets its picks when it is up.
    Page,
    /// The deck builder is open, and this many frames of its steps have passed.
    Deck(u32),
    Playing,
    Settling(u32),
    Saving,
}

pub(crate) fn build(app: &mut App, spec: ShotSpec, seed: u64, dir: Option<PathBuf>) {
    app.insert_resource(crate::deck_screen::NoWrites).insert_resource(Shot {
        spec,
        seed,
        dir,
        stage: Stage::Begin,
    })
    .add_systems(Update, step.after(crate::driver::drive));
}

#[allow(clippy::too_many_arguments)]
fn step(
    mut commands: Commands,
    mut shot: ResMut<Shot>,
    play: Option<ResMut<Play>>,
    notice: Res<StartNotice>,
    library: Res<Library>,
    art: Option<Res<CardArt>>,
    target: Res<ShotTarget>,
    time: Res<Time<Real>>,
    mut out: MessageWriter<UiCommand>,
    mut deck_out: MessageWriter<DeckCommand>,
    screen: Res<State<Screen>>,
    mut next: ResMut<NextState<Screen>>,
    form: Option<ResMut<StartForm>>,
    mut open: ResMut<OpenDropdown>,
    mut cursor: ResMut<crate::dropdown::Cursor>,
) {
    match shot.stage {
        Stage::Begin if shot.spec.start_screen || shot.spec.past_games || shot.spec.splash => {
            if shot.spec.past_games {
                next.set(Screen::PastGames);
            }
            if shot.spec.splash {
                if let Some(share) = shot.spec.splash_lit {
                    // A load that stops part of the way, as a slow one would be seen.
                    let stop = (share.clamp(0.0, 1.0) * 100.0) as usize;
                    let seen = std::sync::atomic::AtomicUsize::new(0);
                    commands.insert_resource(crate::art::ArtProgress::start((0..100).map(|i| i.to_string()).collect(), 1, move |_| {
                        while seen.fetch_add(0, std::sync::atomic::Ordering::Relaxed) >= stop {
                            std::thread::sleep(std::time::Duration::from_secs(1));
                        }
                        seen.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    }));
                }
                next.set(Screen::Splash);
            }
            shot.stage = Stage::Settling(0);
        }
        Stage::Begin if shot.spec.vs_ai => {
            next.set(Screen::VsAi);
            shot.stage = Stage::Page;
        }
        Stage::Page => {
            let Some(mut form) = form else { return };
            if *screen.get() != Screen::VsAi {
                return;
            }
            for (side, name, random) in [
                (Whose::Mine, &shot.spec.picks[0], shot.spec.random[0]),
                (Whose::Bots, &shot.spec.picks[1], shot.spec.random[1]),
            ] {
                if random || name.is_some() {
                    form.pick_for_shot(&library, side, name.as_deref().unwrap_or(""), random);
                }
            }
            open.0 = shot.spec.dropdown;
            // As a click on the button opens it: the list settles on the chosen deck.
            cursor.reveal = 8;
            shot.stage = Stage::Settling(0);
        }
        Stage::Begin if shot.spec.deck.is_some() => {
            next.set(Screen::Decks);
            shot.stage = Stage::Deck(0);
        }
        Stage::Deck(frame) => {
            if *screen.get() != Screen::Decks {
                return;
            }
            let deck = shot.spec.deck.clone().expect("a deck shot");
            let mut paste = |file: &std::path::Path| match std::fs::read_to_string(file) {
                Ok(text) => {
                    deck_out.write(DeckCommand::PasteText(text));
                }
                Err(e) => {
                    error!("{}: {e}", file.display());
                    end(shot.dir.as_deref(), 1);
                }
            };
            match frame {
                0 => {
                    if deck.open != "decks" {
                        deck_out.write(DeckCommand::Open((deck.open != "new").then(|| deck.open.clone())));
                    }
                }
                3 => {
                    if let Some(list) = &deck.list {
                        paste(list);
                    }
                }
                6 => {
                    if let Some(list) = &deck.paste {
                        paste(list);
                    }
                }
                7 => {
                    if let Some(id) = &deck.leader {
                        match library.db.idx(id) {
                            Some(card) => {
                                deck_out.write(DeckCommand::SetLeader(card));
                            }
                            None => {
                                error!("--deck-leader: no card {id}");
                                end(shot.dir.as_deref(), 1);
                            }
                        }
                    }
                }
                9 => {
                    if !deck.search.is_empty() {
                        deck_out.write(DeckCommand::Search(deck.search.clone()));
                    }
                }
                11 => {
                    if deck.show_banned {
                        deck_out.write(DeckCommand::ShowBanned);
                    }
                    if deck.hover {
                        deck_out.write(DeckCommand::ShowSteppers);
                    }
                    if let Some(group) = deck.panel {
                        deck_out.write(DeckCommand::OpenPanel(group));
                    }
                }
                12 => match deck.ask.as_deref() {
                    Some("delete") => {
                        deck_out.write(DeckCommand::Delete);
                    }
                    Some("leave") => {
                        deck_out.write(DeckCommand::Close);
                    }
                    _ => {}
                },
                15 => {
                    shot.stage = Stage::Settling(0);
                    return;
                }
                _ => {}
            }
            shot.stage = Stage::Deck(frame + 1);
        }
        Stage::Begin if shot.spec.replay.is_some() => {
            let file = shot.spec.replay.clone().expect("a replay file");
            out.write(UiCommand::OpenReplay(file));
            shot.stage = Stage::Opening;
        }
        Stage::Opening => {
            if let Some(why) = &notice.0 {
                error!("{why}");
                end(shot.dir.as_deref(), 1);
            }
            if !play.as_deref().is_some_and(Play::replaying) {
                return;
            }
            out.write(UiCommand::ReplayTo(shot.spec.at));
            shot.stage = Stage::Moving;
        }
        Stage::Moving => {
            let Some(mut play) = play else { return };
            let Some(replaying) = play.replay.as_ref() else {
                return;
            };
            let goal = shot.spec.at.min(replaying.replay.fits());
            if replaying.at != goal {
                // The move command is still on its way.
                return;
            }
            if goal != shot.spec.at {
                warn!("--at {}: the replay reaches move {goal}", shot.spec.at);
            }
            play.show_all = shot.spec.show_all;
            play.tools_open = shot.spec.tools;
            if shot.spec.hide {
                if play.session.board(play.show_all).popup.is_some() {
                    play.popup_hidden = Some(play.session.serial());
                } else {
                    warn!("--hide: no pop-up window is up");
                }
            }
            play.dirty = true;
            shot.stage = Stage::Settling(0);
        }
        Stage::Begin => {
            let [mine, bots] = &shot.spec.decks;
            let pick = |side: Whose, name: &str, random: bool| {
                if random {
                    random_deck(&library, shot.seed, side).map(|file| (file, true))
                } else {
                    deck_named(&library, name).map(|i| (library.decks[i].file.clone(), false))
                }
            };
            let [random_mine, random_bots] = shot.spec.random;
            let (Some((mine, at_mine)), Some((bots, at_bots))) =
                (pick(Whose::Mine, mine, random_mine), pick(Whose::Bots, bots, random_bots))
            else {
                error!("screenshot mode needs decks/{mine}.txt and decks/{bots}.txt");
                end(shot.dir.as_deref(), 1);
            };
            out.write(UiCommand::StartWith(
                GameSetup {
                    mine,
                    bots,
                    me: Seat::P0,
                    first: First::Me,
                    seed: shot.seed,
                },
                AtRandom { mine: at_mine, bots: at_bots },
            ));
            shot.stage = Stage::Playing;
        }
        Stage::Playing => {
            let Some(mut play) = play else { return };
            play.speed = BotSpeed::Step;
            if let Some(name) = shot.spec.position.as_deref() {
                #[cfg(feature = "positions")]
                match crate::positions::session(
                    library.db.clone(),
                    name.trim_end_matches("-chosen").trim_end_matches("-character"),
                ) {
                    Some(session) => {
                        play.session = session;
                        // One click of mine, sent as the board sends it, so the picture shows
                        // what is chosen that the table doesn't show yet: a DON!!, or with
                        // `-character-chosen` a Character.
                        if name.ends_with("-chosen") {
                            let character = name.ends_with("-character-chosen");
                            let options = play.session.options();
                            let found = options.iter().find(|o| {
                                if character {
                                    matches!(o.action, optcg_core::Action::Pick(_)) && o.label.starts_with("Rest ")
                                } else {
                                    o.label.starts_with("Rest an active DON!!")
                                }
                            });
                            match found {
                                Some(o) => {
                                    out.write(UiCommand::Choose {
                                        serial: play.session.serial(),
                                        index: o.index,
                                    });
                                }
                                None => warn!("--position {name}: nothing to rest"),
                            }
                        }
                    }
                    None => {
                        error!("--position {name}: no such position");
                        end(shot.dir.as_deref(), 1);
                    }
                }
                #[cfg(not(feature = "positions"))]
                {
                    error!("--position {name} needs a build with --features positions");
                    end(shot.dir.as_deref(), 1);
                }
            }
            let mut rng = Rng::new(shot.seed ^ 0x5407_5407);
            let there = |play: &Play| shot.spec.until.iter().all(|&u| holds(play, u));
            while play.session.serial() < u64::from(shot.spec.moves) || !there(&play) {
                match play.session.waiting() {
                    Waiting::Me => {
                        let n = u32::try_from(play.session.options().len()).expect("few options");
                        let index = rng.below(n) as usize;
                        let serial = play.session.serial();
                        play.session
                            .choose(serial, index)
                            .expect("an offered option plays");
                    }
                    Waiting::Bot => {
                        play.session.bot_move();
                    }
                    Waiting::Over(_) => break,
                }
            }
            if !there(&play) {
                warn!("the game ended before {:?}", shot.spec.until);
            }
            let board = play.session.board(false);
            info!(
                "the shot is at move {}, my hand {}, the bot's {}, Life {} and {}",
                play.session.serial(),
                board.me.hand.len(),
                board.opp.hand_count,
                board.me.life_count,
                board.opp.life_count
            );
            if shot.spec.select.is_none() && shot.spec.until.contains(&Until::Activate) {
                let activated = crate::buttons::activations(&board, &play.session.options());
                play.selected = activated.keys().min().copied();
            }
            if let Some(id) = shot.spec.select.clone() {
                while play.session.waiting() == Waiting::Bot {
                    play.session.bot_move();
                }
                let board = play.session.board(false);
                let mine = std::iter::once(&board.me.leader)
                    .chain(&board.me.characters)
                    .chain(&board.me.stage)
                    .chain(&board.me.hand)
                    .chain(board.tray.iter().flat_map(|t| &t.cards));
                let card = library.db.idx(&id);
                match mine.filter(|b| Some(b.card) == card).find_map(|b| b.uid) {
                    Some(uid) => play.selected = Some(uid),
                    None => {
                        warn!(
                            "--select {id}: none of my cards on the table, in hand or in the prompt"
                        )
                    }
                }
            }
            play.show_all = shot.spec.show_all;
            play.tools_open = shot.spec.tools;
            if shot.spec.trash.is_some() {
                play.trash = shot.spec.trash;
            }
            if shot.spec.pick {
                select_most(&mut play);
            }
            play.reading = shot.spec.detail.as_deref().and_then(|id| {
                let card = library.db.idx(id);
                if card.is_none() {
                    warn!("--detail {id}: no such card");
                }
                card.map(Into::into)
            });
            if shot.spec.hide {
                let serial = play.session.serial();
                if play.session.board(false).popup.is_some() {
                    play.popup_hidden = Some(serial);
                } else {
                    warn!("--hide: no pop-up window is up");
                }
            }
            play.dirty = true;
            shot.stage = Stage::Settling(0);
        }
        Stage::Settling(frames) => {
            if shot.spec.drag && frames == DRAG_FRAME {
                commands.queue(hold_a_drag);
            }
            if shot.spec.scroll_trash && frames == DRAG_FRAME {
                commands.queue(scroll_trash_to_end);
            }
            let settled = art.as_ref().is_none_or(|a| a.settled());
            let loading = frames < MAX_FRAMES && (frames < SETTLE_FRAMES || !settled);
            if loading || time.elapsed_secs() < SETTLE_SECS {
                shot.stage = Stage::Settling(frames + 1);
                return;
            }
            let (path, size, dir) = (shot.spec.path.clone(), target.1, shot.dir.clone());
            commands.spawn(ReadbackOnce::texture(target.0.clone())).observe(
                move |done: On<ReadbackComplete>| {
                    let Some(pixels) = unpad_rows(&done.data, size.x as usize * 4, size.y as usize)
                    else {
                        error!(
                            "the read-back picture has {} bytes, too few for {}x{} pixels",
                            done.data.len(),
                            size.x,
                            size.y
                        );
                        end(dir.as_deref(), 1);
                    };
                    let image = Image::new(
                        Extent3d {
                            width: size.x,
                            height: size.y,
                            depth_or_array_layers: 1,
                        },
                        TextureDimension::D2,
                        pixels,
                        TextureFormat::Rgba8UnormSrgb,
                        RenderAssetUsages::default(),
                    );
                    if is_flat(&image) {
                        error!("the saved picture is one flat color, so nothing was drawn");
                        end(dir.as_deref(), 1);
                    }
                    let saved = image
                        .try_into_dynamic()
                        .map_err(|e| e.to_string())
                        .and_then(|picture| picture.into_rgb8().save(&path).map_err(|e| e.to_string()));
                    match saved {
                        Ok(()) => end(dir.as_deref(), 0),
                        Err(why) => {
                            error!("the picture wasn't saved: {why}");
                            end(dir.as_deref(), 1);
                        }
                    }
                },
            );
            shot.stage = Stage::Saving;
        }
        Stage::Saving => {}
    }
}

/// Whether the game is at the position `until` names.
fn holds(play: &Play, until: Until) -> bool {
    let board = play.session.board(false);
    let mine = play.session.waiting() == Waiting::Me;
    match until {
        Until::PutBack(n) => mine && board.arrange.is_some_and(|a| a.cards.len() >= n),
        Until::Trigger => {
            mine && board
                .popup
                .is_some_and(|p| p.kind == optcg_play::popup::PopUpKind::Trigger)
        }
        Until::Activate => {
            mine && !crate::buttons::activations(&board, &play.session.options()).is_empty()
        }
        Until::Window(kind) => mine && board.popup.as_ref().is_some_and(|p| p.kind == kind),
        Until::EffectStep => board.step.is_some() && !play.session.nothing_to_choose(),
        Until::Tray(n) => mine && board.tray.is_some_and(|t| t.cards.len() >= n),
        Until::BotEffect => play.session.waiting() == Waiting::Bot && board.resolving.is_some(),
        Until::Hand(n) => board.me.hand.len() >= n,
        Until::BotHand(n) => usize::from(board.opp.hand_count) >= n,
        Until::ManyPicks => mine && board.many.is_some(),
        Until::Attack(whose) => {
            board.battle.is_some_and(|b| b.defender.is_some())
                && board.my_turn == (whose == Whose::Mine)
        }
        Until::Don(n) => {
            usize::from(board.me.don_active + board.me.don_rested) >= n
                && board.me.leader.don > 0
                && board.me.characters.iter().any(|c| c.don > 0)
        }
        Until::CostDon(n) => {
            let sides = [&board.me, &board.opp];
            sides
                .iter()
                .any(|s| usize::from(s.don_active + s.don_rested) >= n && s.don_rested > 0)
                && sides.iter().any(|s| s.leader.don > 0)
                && sides.iter().any(|s| s.characters.iter().any(|c| c.don > 0))
        }
        Until::Trash(Whose::Mine, n) => board.me.trash.len() >= n,
        Until::Trash(Whose::Bots, n) => board.opp.trash.len() >= n,
    }
}

/// Scrolls the trash look to its end, as the wheel would.
fn scroll_trash_to_end(world: &mut World) {
    let mut q = world.query_filtered::<(&ComputedNode, &mut ScrollPosition), With<PopUpCards>>();
    let Some((node, mut at)) = q.iter_mut(world).next() else {
        warn!("--scroll-trash: the trash look isn't open");
        return;
    };
    let room = (node.content_size() - node.size()) * node.inverse_scale_factor;
    at.y = room.y.max(0.0);
}

/// Selects the cards of my step that picks several, in order, as many as it takes.
fn select_most(play: &mut Play) {
    let Some(many) = play.session.board(false).many else {
        warn!("--many-picks: no step that picks several");
        return;
    };
    let mut picked = Vec::new();
    for &uid in &many.cards {
        picked.push(uid);
        if !play.session.picks_fit(&picked) {
            picked.pop();
        }
        if picked.len() == many.most {
            break;
        }
    }
    play.picked = Some((play.session.serial(), picked));
}

/// The settling frame the drag starts at: the row is laid out by then.
const DRAG_FRAME: u32 = 10;

/// Drags the first put-back card past the middle of the second, as picking would, and leaves it
/// held there.
fn hold_a_drag(world: &mut World) {
    use bevy::camera::NormalizedRenderTarget;
    use bevy::picking::backend::HitData;
    use bevy::picking::events::{Pointer, PointerDrag, PointerDragStart};
    use bevy::picking::pointer::{Location, PointerButton, PointerId};
    use bevy::ui::UiGlobalTransform;
    use bevy::window::WindowRef;
    let mut q = world.query::<(
        Entity,
        &crate::PutBackCard,
        &ComputedNode,
        &UiGlobalTransform,
    )>();
    let mut cards: Vec<(Entity, Vec2, Vec2)> = q
        .iter(world)
        .map(|(e, _, node, at)| {
            let scale = node.inverse_scale_factor;
            (e, at.translation * scale, node.size() * scale)
        })
        .collect();
    cards.sort_by(|a, b| {
        (a.1.y.round(), a.1.x)
            .partial_cmp(&(b.1.y.round(), b.1.x))
            .expect("placed")
    });
    let [(card, start, _), (_, next, size), ..] = cards[..] else {
        warn!("--drag: no put-back of two cards");
        return;
    };
    let Some(window) = world
        .query_filtered::<Entity, With<bevy::window::PrimaryWindow>>()
        .iter(world)
        .next()
    else {
        return;
    };
    let pointer = |at: Vec2| {
        Pointer::new(
            PointerId::Mouse,
            Location {
                target: NormalizedRenderTarget::Window(
                    WindowRef::Entity(window)
                        .normalize(Some(window))
                        .expect("the window"),
                ),
                position: at,
            },
        )
    };
    let to = next + Vec2::new(size.x * 0.2, -size.y * 0.15);
    world.trigger(PointerDragStart {
        entity: card,
        pointer: pointer(start),
        button: PointerButton::Primary,
        hit: HitData::new(Entity::PLACEHOLDER, 0.0, None, None),
    });
    world.flush();
    world.trigger(PointerDrag {
        entity: card,
        pointer: pointer(to),
        button: PointerButton::Primary,
        distance: to - start,
        delta: to - start,
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::asset::RenderAssetUsages;
    use bevy::render::render_resource::{Extent3d, TextureDimension};

    fn picture(pixels: Vec<u8>) -> Image {
        Image::new(
            Extent3d {
                width: 2,
                height: 2,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            pixels,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        )
    }

    /// A row of 3 pixels is 12 bytes, and the GPU pads it to 256: the padding goes, and so does
    /// nothing else. A width that needs none is left as it is.
    #[test]
    fn unpadding_keeps_each_rows_pixels_and_drops_the_rest() {
        let (row, padded) = (12, 256);
        let mut data = Vec::new();
        for y in 0..3u8 {
            data.extend((0..row as u8).map(|x| y * 20 + x));
            data.extend(std::iter::repeat_n(0xEE, padded - row));
        }
        let got = unpad_rows(&data, row, 3).expect("three padded rows");
        let want: Vec<u8> = (0..3u8).flat_map(|y| (0..row as u8).map(move |x| y * 20 + x)).collect();
        assert_eq!(got, want);
        let exact: Vec<u8> = (0..512).map(|i| (i % 251) as u8).collect();
        assert_eq!(unpad_rows(&exact, 256, 2).as_deref(), Some(&exact[..]));
        assert_eq!(unpad_rows(&exact, 12, 2).map(|v| v.len()), Some(24));
        assert_eq!(unpad_rows(&data[..data.len() - 300], row, 3), None, "too short for 3 rows");
    }

    /// A picture that was never drawn, or drawn in one color, fails the shot.
    #[test]
    fn one_flat_color_is_flat_and_any_other_picture_is_not() {
        assert!(is_flat(&picture(vec![0; 16])));
        assert!(is_flat(&picture([10, 20, 30, 255].repeat(4))));
        let mut one_off = [10, 20, 30, 255].repeat(4);
        one_off[15] = 254;
        assert!(!is_flat(&picture(one_off)));
    }
}
