/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.435225
+ Revised: 	2026/12/29 11:17:41.370383
*/

//! Sets each scene, lets it settle and takes the picture.

mod licence;

use bevy::app::AppExit;
use bevy::camera::{ImageRenderTarget, RenderTarget};
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bromar_language::Language::{self, English, Galician};
use bromar_rivals::{Setup, Skill, Table, plan};
use bromar_rules::{Army, March, Offer, PactKind, PlayerId, Stance, Victory};
use bromar_save::{Summary, Unreadable};
use bromar_steward::Plan;
use bromar_storage::Look::{self, OldAtlas, Painted, WarRoom};
use bromar_storage::{GameId, Scheme};
use bromar_ui_board::Eye;
use bromar_ui_shared::shelf::{Kept, Shelf, Trouble};
use bromar_ui_shared::upkeep::Upkeep;
use bromar_ui_shared::{Choice, Desk, Page, Permit, Prefs, Speech, Stage};
use bromar_updater::{HttpError, ReleaseError, SourceFailure, State, Version};
use bromar_world::{Atlas, RegionId, World};
use licence::Said::{self, *};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// Frames that a scene gets to settle.
const SETTLING: u32 = 30;
/// Frames before the first one, while the graphics card gets ready.
const WARMING: u32 = 150;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shot {
    Start,
    Open(Page),
    FirstTurn,
    Attack,
    Marching,
    Realm,
    Region,
    LongMarch,
    Treaties,
    Later(World),
    /// The map from as near as one can come.
    Near(World),
    Broken,
    /// A newer version, on the first screen, in the settings or during a game.
    Offered,
    Fetching,
    Unreached,
    Over,
    /// What the licence says.
    Licence(Said),
}
use Shot::{
    Attack, Broken, Fetching, FirstTurn, Later, Licence, LongMarch, Marching, Near, Offered, Open,
    Over, Realm, Region, Start, Treaties, Unreached,
};

const LIGHT: Scheme = Scheme::Light;
const DARK: Scheme = Scheme::Dark;

const SCENES: &[(Shot, Language, Look, Scheme)] = &[
    (Start, English, Painted, LIGHT),
    (Start, Galician, WarRoom, DARK),
    (Open(Page::NewGame), Galician, Painted, DARK),
    (Open(Page::NewGame), English, OldAtlas, LIGHT),
    (Open(Page::Games), English, Painted, LIGHT),
    (Open(Page::Games), Galician, OldAtlas, DARK),
    (Open(Page::Help), Galician, Painted, LIGHT),
    (Open(Page::Help), English, WarRoom, DARK),
    (Open(Page::Settings), Galician, OldAtlas, LIGHT),
    (Open(Page::Settings), English, WarRoom, LIGHT),
    (Open(Page::About), English, Painted, DARK),
    (Open(Page::About), Galician, OldAtlas, LIGHT),
    (FirstTurn, English, Painted, LIGHT),
    (Open(Page::Pause), Galician, Painted, DARK),
    (Attack, Galician, Painted, LIGHT),
    (Attack, English, OldAtlas, LIGHT),
    (Attack, Galician, WarRoom, DARK),
    (Realm, English, Painted, LIGHT),
    (Realm, Galician, Painted, DARK),
    (Realm, Galician, OldAtlas, LIGHT),
    (Realm, English, OldAtlas, DARK),
    (Realm, English, WarRoom, LIGHT),
    (Realm, Galician, WarRoom, DARK),
    (Region, Galician, Painted, LIGHT),
    (Region, English, WarRoom, DARK),
    (LongMarch, English, Painted, LIGHT),
    (LongMarch, Galician, OldAtlas, DARK),
    (Marching, English, Painted, DARK),
    (Marching, English, OldAtlas, DARK),
    (Treaties, English, WarRoom, LIGHT),
    (Treaties, Galician, Painted, DARK),
    (Broken, Galician, Painted, LIGHT),
    (Offered, English, Painted, LIGHT),
    (Fetching, Galician, WarRoom, DARK),
    (Offered, Galician, Painted, DARK),
    (Unreached, Galician, OldAtlas, LIGHT),
    (Later(World::Few), Galician, Painted, DARK),
    (Later(World::More), English, OldAtlas, LIGHT),
    (Later(World::Many), English, Painted, LIGHT),
    (Later(World::Many), Galician, WarRoom, DARK),
    (Near(World::Many), English, Painted, LIGHT),
    (Near(World::Many), Galician, OldAtlas, LIGHT),
    (Near(World::Many), English, WarRoom, DARK),
    (Near(World::Few), Galician, Painted, DARK),
    (Over, English, OldAtlas, LIGHT),
    (Over, Galician, WarRoom, DARK),
    (Over, Galician, Painted, LIGHT),
    (Licence(NoKey), Galician, Painted, LIGHT),
    (Licence(NoKey), English, WarRoom, DARK),
    (Licence(Asking), English, Painted, LIGHT),
    (Licence(Asking), Galician, Painted, DARK),
    (Licence(Wrong), English, OldAtlas, LIGHT),
    (Licence(Wrong), Galician, Painted, DARK),
    (Licence(Elsewhere), Galician, WarRoom, LIGHT),
    (Licence(Elsewhere), Galician, OldAtlas, DARK),
    (Licence(Cancelled), Galician, Painted, LIGHT),
    (Licence(Cancelled), Galician, WarRoom, DARK),
    (Licence(Ended), Galician, OldAtlas, LIGHT),
    (Licence(Ended), English, Painted, DARK),
    (Licence(Withdrawn), Galician, Painted, LIGHT),
    (Licence(Withdrawn), Galician, Painted, DARK),
    (Licence(Offline), Galician, Painted, LIGHT),
    (Licence(Offline), English, OldAtlas, DARK),
    (Licence(Hasty), English, Painted, LIGHT),
    (Licence(Hasty), Galician, Painted, DARK),
    (Licence(Unreachable), Galician, Painted, LIGHT),
    (Licence(Unreachable), Galician, WarRoom, DARK),
    (Licence(Unconfirmed), Galician, OldAtlas, LIGHT),
    (Licence(Unconfirmed), Galician, Painted, DARK),
    (Licence(FullDisk), Galician, WarRoom, LIGHT),
    (Licence(FullDisk), Galician, Painted, DARK),
    (Licence(Outdated), Galician, Painted, LIGHT),
    (Licence(Soon), Galician, Painted, LIGHT),
    (Licence(Soon), English, Painted, DARK),
    (Licence(Starting), English, Painted, LIGHT),
    (Licence(Starting), Galician, WarRoom, DARK),
    (Licence(NotStarted), Galician, Painted, LIGHT),
    (Licence(NotStarted), English, OldAtlas, DARK),
    (Licence(TrialOver), English, OldAtlas, LIGHT),
    (Licence(TrialOver), Galician, Painted, DARK),
    (Licence(VirtualMachine), Galician, WarRoom, LIGHT),
    (Licence(VirtualMachine), English, Painted, DARK),
    (Licence(Trying), Galician, Painted, LIGHT),
    (Licence(Trying), English, WarRoom, DARK),
    (Licence(TryingKey), English, Painted, LIGHT),
    (Licence(TryingKey), Galician, OldAtlas, DARK),
    (Licence(TryingSettings), Galician, OldAtlas, LIGHT),
    (Licence(TryingSettings), English, Painted, DARK),
    (Licence(Ending), Galician, Painted, LIGHT),
    (Licence(Ending), English, WarRoom, DARK),
];

/// The screen that the pictures are taken of.
#[derive(Clone, Copy)]
pub struct Screen {
    pub width: u32,
    pub height: u32,
    /// How many dots of the screen make one point of the desktop.
    pub scale: f32,
}

#[derive(Resource)]
struct Show {
    folder: PathBuf,
    scenes: Vec<(usize, (Shot, Language, Look, Scheme))>,
    warmed: u32,
    waited: u32,
    screen: Screen,
    picture: Handle<Image>,
}

impl Show {
    fn target(&self) -> RenderTarget {
        let scale_factor = self.screen.scale;
        RenderTarget::Image(ImageRenderTarget { handle: self.picture.clone(), scale_factor })
    }
}

pub fn build(app: &mut App, folder: PathBuf, (only, screen): (&str, Screen)) {
    let format = TextureFormat::Rgba8UnormSrgb;
    let mut picture = Image::new_target_texture(screen.width, screen.height, format, None);
    picture.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let picture = app.world_mut().resource_mut::<Assets<Image>>().add(picture);
    let wanted = |scene: &(usize, _)| name(scene).contains(only);
    let mut scenes: Vec<_> = SCENES.iter().copied().enumerate().filter(wanted).collect();
    scenes.reverse();
    app.insert_resource(Show { folder, scenes, warmed: 0, waited: 0, picture, screen });
    // The updater and the licence must not speak over what a scene says of them.
    let quiet = |mut commands: Commands| {
        commands.remove_resource::<bromar::Renewer>();
        commands.remove_resource::<bromar::Licensing>();
    };
    app.add_systems(PostStartup, (aim, quiet));
    app.add_systems(Update, direct);
}

fn name((number, scene): &(usize, (Shot, Language, Look, Scheme))) -> String {
    let (scene, language, look, scheme) = scene;
    let scene = format!("{scene:?}").replace(['(', ')'], "-");
    format!("{number:02}-{scene}-{look:?}-{scheme:?}-{}.png", language.code())
}

fn aim(show: Res<Show>, eye: Single<Entity, With<Camera2d>>, mut commands: Commands) {
    commands.entity(*eye).insert(show.target());
}

fn direct(mut show: ResMut<Show>, mut commands: Commands) {
    let Some(scene) = show.scenes.last().copied() else {
        commands.write_message(AppExit::Success);
        return;
    };
    show.warmed += 1;
    if show.warmed < WARMING {
        return;
    }
    // Again two frames later, because a change of stage closes the page.
    if show.waited == 0 || show.waited == 2 {
        commands.run_system_cached_with(set, scene.1);
    }
    if show.waited == 3 {
        commands.run_system_cached_with(come_near, scene.1.0);
    }
    show.waited += 1;
    if show.waited == SETTLING {
        commands
            .spawn(Screenshot(show.target()))
            .observe(save_to_disk(show.folder.join(name(&scene))))
            .observe(|_: On<ScreenshotCaptured>, mut show: ResMut<Show>| {
                show.scenes.pop();
                show.waited = 0;
            });
    }
}

fn come_near(In(scene): In<Shot>, mut eye: Single<&mut Eye>) {
    match scene {
        // The camera stops where it may not come nearer.
        Near(_) => eye.part = Eye::CLOSEST,
        Later(_) => eye.part = 0.34,
        _ => {}
    }
}

fn set(
    In((scene, language, look, scheme)): In<(Shot, Language, Look, Scheme)>,
    (mut speech, mut prefs, mut page): (ResMut<Speech>, ResMut<Prefs>, ResMut<Page>),
    (mut shelf, mut trouble, mut upkeep): (ResMut<Shelf>, ResMut<Trouble>, ResMut<Upkeep>),
    (mut next, mut permit, mut commands): (ResMut<NextState<Stage>>, ResMut<Permit>, Commands),
) {
    speech.0 = language;
    (prefs.0.look, prefs.0.scheme) = (look, scheme);
    *upkeep = renewal(scene);
    *permit = licence::permit(scene);
    *page = match scene {
        Open(page) => page,
        Unreached | Licence(Soon | TryingSettings) => Page::Settings,
        Licence(Trying | Ending) => Page::Table,
        Licence(_) => Page::Licence,
        _ => Page::Table,
    };
    *trouble = if scene == Broken { Trouble::NotSaved } else { Trouble::None };
    shelf.0 = kept();
    next.set_if_different(match scene {
        _ if outside(scene) => Stage::Start,
        Marching => Stage::March,
        Over => Stage::Over,
        _ => Stage::Orders,
    });
    if !outside(scene) {
        commands.insert_resource(desk(scene));
    }
}

/// Whether no game is on the table.
const fn outside(scene: Shot) -> bool {
    use Page::{About, Games, Help, NewGame};
    if matches!(scene, Licence(Ending)) {
        return false;
    }
    matches!(scene, Start | Offered | Unreached | Licence(_) | Open(NewGame | Games | Help | About))
}

/// What the updater would say.
fn renewal(scene: Shot) -> Upkeep {
    let version = Version::new(0, 2, 0);
    let state = match scene {
        Offered | Licence(Outdated) => {
            State::Available { version, page: String::new(), hidden: false }
        }
        Fetching => {
            State::Downloading { version, progress: None, stage: bromar_updater::Stage::Fetching }
        }
        Unreached => State::CheckFailed { reasons: ["GitHub", "GitLab"].map(unreached).into() },
        _ => return Upkeep::default(),
    };
    Upkeep { state, ..Upkeep::default() }
}

fn unreached(source: &str) -> SourceFailure {
    let reason = ReleaseError::Http(HttpError::HostNotFound);
    SourceFailure { source: source.to_owned(), reason }
}

fn setup(world: World) -> Setup {
    let home = world.find("iberia").unwrap_or(Choice::default().0.home);
    Setup {
        home,
        rivals: 4,
        skill: Skill::Fair,
        clock: Some(90),
        seed: 5,
        victory: Victory::Conquest,
    }
}

/// Some games for the list, one of them damaged.
fn kept() -> Vec<Kept> {
    let one = |id: u32, world, over| Summary { setup: setup(world), turn: id * 7, over };
    let ago = |minutes: u64| SystemTime::now() - Duration::from_secs(minutes * 60);
    vec![
        Kept { id: GameId(4), saved: ago(3), summary: Ok(one(4, World::Many, false)) },
        Kept { id: GameId(3), saved: ago(200), summary: Ok(one(3, World::Few, true)) },
        Kept { id: GameId(2), saved: ago(1800), summary: Err(Unreadable::TooNew(9)) },
        Kept { id: GameId(1), saved: ago(9000), summary: Err(Unreadable::Damaged(String::new())) },
    ]
}

/// A game in the state that the scene shows.
fn desk(scene: Shot) -> Desk {
    let world = if let Later(world) | Near(world) = scene { world } else { World::Few };
    let mut desk = Desk::new(Atlas::of(world), setup(world), Plan::default());
    match scene {
        Attack => {
            meet_a_rival(&mut desk);
        }
        Marching => play(&mut desk, 7),
        Realm => {
            play(&mut desk, 9);
            desk.at_realm = true;
        }
        Region => {
            play(&mut desk, 9);
            desk.next_waiting();
            desk.chosen.iter().for_each(|region| desk.table.plan.flag = Some(*region));
        }
        LongMarch => {
            play(&mut desk, 9);
            march_far(&mut desk);
        }
        Treaties => {
            desk.partner = Some(PlayerId(2));
            desk.propose(PactKind::Trade, Table::ME);
            // It has nothing to fear, so this is refused.
            desk.propose(PactKind::Tribute(2), PlayerId(2));
            let (by, to) = (PlayerId(3), Table::ME);
            let offer = Offer { by, to, kind: PactKind::Peace, payer: by, secret: true };
            desk.table.offers = vec![offer];
        }
        Near(_) => play(&mut desk, 14),
        Later(_) => {
            play(&mut desk, 14);
            desk.next_waiting();
        }
        Over => play(&mut desk, 90),
        _ => {}
    }
    desk
}

/// Puts a rival next door and prepares an attack on it.
fn meet_a_rival(desk: &mut Desk) {
    let near = desk.table.atlas.around(desk.chosen.expect("a home")).to_vec();
    let home = desk.table.setup.home;
    if let Some(region) = near.first() {
        let land = &mut desk.table.game.lands[region.index()];
        (land.owner, land.troops) = (Some(PlayerId(2)), Army::new([4, 3, 0]));
        desk.table.game.lands[home.index()].troops = Army::new([5, 2, 2]);
        desk.sight = desk.table.sight();
        desk.sight.habits[2].defence = Some(Stance::Ambush);
        desk.click(*region);
    }
}

/// Sends soldiers from one end of the land to the other.
fn march_far(desk: &mut Desk) {
    desk.plan_anew(|plan| plan.forward = false);
    let world = desk.sight.known_world();
    let mine = || world.world.regions().filter(|region| desk.owns(*region));
    let far = mine()
        .filter(|from| !desk.idle(*from).is_empty())
        .flat_map(|from| mine().map(move |to| (from, to)));
    let long = |(from, to): &(RegionId, RegionId)| {
        let march = March::new((*from, *to), 1);
        world.route(&desk.table.atlas, (Table::ME, &march)).len()
    };
    let Some((from, to)) = far.max_by_key(long) else { return };
    desk.chosen = Some(from);
    desk.point_at(to);
}

/// Lets a rival's mind play for the person.
fn play(desk: &mut Desk, turns: u32) {
    for _ in 0..turns {
        if desk.is_over() {
            return;
        }
        desk.draft = plan(&desk.sight, &desk.table.atlas, Skill::Fair);
        desk.end_turn();
    }
}
