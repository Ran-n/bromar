/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.435225
+ Revised: 	2026/12/27 21:30:49.435225
*/

//! Sets each scene, lets it settle and takes the picture.

use bevy::app::AppExit;
use bevy::camera::RenderTarget;
use bevy::prelude::*;
use bevy::render::render_resource::{TextureFormat, TextureUsages};
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured, save_to_disk};
use bromar_language::Language;
use bromar_rivals::{Table, plan};
use bromar_rules::{Offer, PactKind, PlayerId};
use bromar_ui_shared::theme::Theme;
use bromar_ui_shared::{Desk, Homes, Speech, Stage, WorldMap};
use std::path::PathBuf;

/// Frames that a scene gets to settle.
const SETTLING: u32 = 25;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scene {
    Start,
    FirstTurn,
    Attack,
    Marching,
    Treaties,
    Later,
    Over,
}

const SCENES: [(Scene, Language, bool); 9] = [
    (Scene::Start, Language::English, true),
    (Scene::Start, Language::Galician, false),
    (Scene::FirstTurn, Language::English, true),
    (Scene::Attack, Language::Galician, true),
    (Scene::Marching, Language::English, false),
    (Scene::Treaties, Language::English, false),
    (Scene::Treaties, Language::Galician, true),
    (Scene::Later, Language::Galician, false),
    (Scene::Over, Language::English, true),
];

#[derive(Resource)]
struct Show {
    folder: PathBuf,
    next: usize,
    waited: u32,
    picture: Handle<Image>,
    desk: Desk,
}

pub fn build(app: &mut App, folder: PathBuf) {
    let format = TextureFormat::Rgba8UnormSrgb;
    let mut picture = Image::new_target_texture(1920, 1080, format, None);
    picture.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let picture = app.world_mut().resource_mut::<Assets<Image>>().add(picture);
    let map = app.world().resource::<WorldMap>().0.clone();
    let desk = Desk::new(map, *app.world().resource::<Homes>(), 5);
    app.insert_resource(Show { folder, next: 0, waited: 0, picture, desk });
    app.add_systems(PostStartup, aim);
    app.add_systems(Update, direct);
}

fn aim(show: Res<Show>, eye: Single<Entity, With<Camera2d>>, mut commands: Commands) {
    commands.entity(*eye).insert(RenderTarget::Image(show.picture.clone().into()));
}

fn direct(
    mut show: ResMut<Show>,
    mut choices: (ResMut<Speech>, ResMut<Theme>),
    mut next: ResMut<NextState<Stage>>,
    mut commands: Commands,
) {
    let Some((scene, language, light)) = SCENES.get(show.next).copied() else {
        commands.write_message(AppExit::Success);
        return;
    };
    if show.waited == 0 {
        choices.0.0 = language;
        *choices.1 = if light { Theme::LIGHT } else { Theme::DARK };
        show.set(scene, &mut commands);
        next.set(match scene {
            Scene::Start => Stage::Start,
            Scene::Marching => Stage::March,
            Scene::Over => Stage::Over,
            _ => Stage::Orders,
        });
    }
    show.waited += 1;
    if show.waited == SETTLING {
        let file = format!("{}-{scene:?}-{}.png", show.next, language.code());
        commands
            .spawn(Screenshot::image(show.picture.clone()))
            .observe(save_to_disk(show.folder.join(file)))
            .observe(|_: On<ScreenshotCaptured>, mut show: ResMut<Show>| {
                show.next += 1;
                show.waited = 0;
            });
    }
}

impl Show {
    fn set(&mut self, scene: Scene, commands: &mut Commands) {
        let desk = &mut self.desk;
        match scene {
            Scene::Start => return,
            Scene::FirstTurn => {}
            Scene::Attack => {
                let near = desk.table.atlas.around(desk.chosen.expect("a home")).to_vec();
                near.first().iter().for_each(|region| desk.click(**region));
            }
            Scene::Marching => play(desk, 7),
            Scene::Treaties => {
                desk.partner = Some(PlayerId(2));
                desk.propose(PactKind::Trade, Table::ME);
                let (by, to) = (PlayerId(3), Table::ME);
                let offer = Offer { by, to, kind: PactKind::Peace, payer: by, secret: true };
                desk.table.offers = vec![offer];
            }
            Scene::Later => {
                play(desk, 12);
                desk.chosen = desk.table.game.held_by(Table::ME).next();
            }
            Scene::Over => play(desk, 60),
        }
        commands.insert_resource(desk.clone());
    }
}

/// Lets a rival's mind play for the person.
fn play(desk: &mut Desk, turns: u32) {
    for _ in 0..turns {
        if desk.is_over() {
            return;
        }
        desk.draft = plan(&desk.sight, &desk.table.atlas);
        desk.end_turn();
    }
}
