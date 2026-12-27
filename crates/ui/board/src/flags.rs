/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.621627
+ Revised: 	2026/12/27 21:30:49.621627
*/

//! A flag with the number of soldiers on every region in sight, castles, and marching armies.

use crate::camera::Eye;
use crate::place::{Way, seat};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bromar_rules::{Event, Land, March, PlayerId};
use bromar_ui_shared::canvas::Canvas;
use bromar_ui_shared::desk::Marching;
use bromar_ui_shared::theme::Letters;
use bromar_ui_shared::{Desk, Homes, Stage, WorldMap, colour_of};
use bromar_world::RegionId;

/// The pictures that stand on the map.
#[derive(Resource)]
struct Pictures {
    flags: HashMap<Option<PlayerId>, Handle<Image>>,
    castle: Handle<Image>,
    swords: Handle<Image>,
}

/// Anything standing on the map.
#[derive(Component)]
#[require(KeepSize)]
struct Standing;

/// Grows less than the land when one comes closer.
#[derive(Component, Default)]
pub struct KeepSize;

/// An army on its way.
#[derive(Component)]
struct Walking(Way);

pub fn build(app: &mut App) {
    app.add_systems(PreStartup, draw_all);
    let changed = resource_exists_and_changed::<Desk>
        .or_else(state_changed::<Stage>)
        .or_else(resource_changed::<Homes>);
    app.add_systems(PostUpdate, (stand.run_if(changed), walk, keep_size).chain());
}

const fn at(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

const INK: Color = Color::srgb(0.17, 0.11, 0.09);

fn draw_all(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let players = std::iter::once(None).chain((0..6).map(|number| Some(PlayerId(number))));
    let flags = players.map(|player| (player, images.add(flag(colour_of(player)).picture())));
    commands.insert_resource(Pictures {
        flags: flags.collect(),
        castle: images.add(castle().picture()),
        swords: images.add(swords().picture()),
    });
}

fn flag(colour: Color) -> Canvas {
    let mut canvas = Canvas::new(128, 128);
    canvas.ellipse(Color::srgba(0.0, 0.0, 0.0, 0.3), (at(0.24, 0.93), at(0.17, 0.05)), 0.0);
    canvas.line(INK, [at(0.18, 0.08), at(0.18, 0.92)], 0.055);
    let cloth = [at(0.18, 0.08), at(0.97, 0.08), at(0.97, 0.60), at(0.18, 0.60)];
    canvas.polygon(INK, &cloth);
    let cloth = [at(0.215, 0.115), at(0.935, 0.115), at(0.935, 0.565), at(0.215, 0.565)];
    canvas.polygon(colour, &cloth);
    let fold = [at(0.215, 0.49), at(0.935, 0.49), at(0.935, 0.565), at(0.215, 0.565)];
    canvas.polygon(Color::srgba(0.0, 0.0, 0.0, 0.16), &fold);
    canvas
}

fn castle() -> Canvas {
    let mut canvas = Canvas::new(96, 96);
    for (colour, rim) in [(INK, 0.04), (Color::srgb(0.80, 0.77, 0.70), 0.0)] {
        for (left, right, top) in [(0.10, 0.34, 0.26), (0.66, 0.90, 0.26), (0.30, 0.70, 0.46)] {
            let corners = [
                at(left - rim, top - rim),
                at(right + rim, top - rim),
                at(right + rim, 0.88 + rim),
                at(left - rim, 0.88 + rim),
            ];
            canvas.polygon(colour, &corners);
        }
    }
    for x in [0.16, 0.28, 0.72, 0.84] {
        canvas.line(Color::srgb(0.80, 0.77, 0.70), [at(x, 0.19), at(x, 0.25)], 0.07);
    }
    canvas.line(INK, [at(0.5, 0.72), at(0.5, 0.90)], 0.17);
    canvas
}

fn swords() -> Canvas {
    let mut canvas = Canvas::new(96, 96);
    for (colour, thick) in [(INK, 0.17), (Color::srgb(0.98, 0.95, 0.86), 0.075)] {
        for [from, to] in [[at(0.16, 0.14), at(0.84, 0.86)], [at(0.84, 0.14), at(0.16, 0.86)]] {
            canvas.line(colour, [from, to], thick);
            let guard = from.lerp(to, 0.76);
            let side = (to - from).perp() * 0.15;
            canvas.line(colour, [guard - side, guard + side], thick);
        }
    }
    canvas
}

/// The means to put things on the map.
#[derive(bevy::ecs::system::SystemParam)]
struct Hands<'w, 's> {
    commands: Commands<'w, 's>,
    pictures: Res<'w, Pictures>,
    letters: Res<'w, Letters>,
    map: Res<'w, WorldMap>,
}

impl Hands<'_, '_> {
    /// Puts up a flag with a number, its foot at the place.
    fn flag(&mut self, owner: Option<PlayerId>, troops: u32, place: Vec2) -> Entity {
        let picture = self.pictures.flags.get(&owner).cloned().unwrap_or_default();
        let sprite = Sprite { custom_size: Some(Vec2::splat(44.0)), ..Sprite::from_image(picture) };
        let height = 10.0 - place.y * 0.001;
        let pole = Transform::from_translation(place.extend(height));
        let pole = (Standing, pole, Visibility::default());
        let pole = self.commands.spawn(pole).id();
        let cloth = Transform::from_xyz(14.0, 19.0, 0.001);
        self.commands.spawn((sprite, cloth, Pickable::IGNORE, ChildOf(pole)));
        let ink = if owner.is_some() { Color::WHITE } else { INK };
        let font = self.letters.bold_of(17.0);
        let number = Transform::from_xyz(17.3, 26.2, 0.002);
        let text = (Text2d::new(troops.to_string()), font, TextColor(ink), number);
        self.commands.spawn((text, Pickable::IGNORE, ChildOf(pole)));
        pole
    }

    fn beside(&mut self, pole: Entity, picture: Handle<Image>, place: Vec2) {
        let sprite = Sprite { custom_size: Some(Vec2::splat(24.0)), ..Sprite::from_image(picture) };
        let place = Transform::from_translation(place.extend(0.0));
        self.commands.spawn((sprite, place, Pickable::IGNORE, ChildOf(pole)));
    }

    fn land(&mut self, region: RegionId, land: &Land) -> Entity {
        let place = seat(&self.map.0, region) - Vec2::new(8.0, 14.0);
        let pole = self.flag(land.owner, land.troops, place);
        if land.castle {
            self.beside(pole, self.pictures.castle.clone(), at(-13.0, 6.0));
        }
        pole
    }

    fn army(&mut self, player: PlayerId, march: &March) {
        for way in Way::between(&self.map.0, march.from, march.to) {
            let pole = self.flag(Some(player), march.troops, way.at(0.0));
            self.commands.entity(pole).insert(Walking(way));
        }
    }
}

fn stand(
    old: Query<Entity, With<Standing>>,
    stage: Res<State<Stage>>,
    now: (Option<Res<Desk>>, Res<Homes>),
    mut hands: Hands,
) {
    let (desk, homes) = now;
    old.iter().for_each(|old| hands.commands.entity(old).despawn());
    let Some(desk) = desk.filter(|_| *stage.get() != Stage::Start) else {
        let home = Land {
            owner: Some(PlayerId(0)),
            troops: bromar_rules::pace::FIRST_TROOPS,
            castle: true,
        };
        hands.land(homes.home, &home);
        return;
    };
    let marching = *stage.get() == Stage::March;
    let sight = if marching { &desk.before } else { &desk.sight };
    for region in RegionId::all() {
        let Some(mut land) = sight.land(region).copied() else { continue };
        let leaving = if marching { gone(&desk.news, region) } else { desk.draft.leaving(region) };
        land.troops = land.troops.saturating_sub(leaving);
        let pole = hands.land(region, &land);
        if !marching && fought_over(&desk.news, region) {
            hands.beside(pole, hands.pictures.swords.clone(), at(12.0, -8.0));
        }
    }
    if marching {
        for event in &desk.news {
            if let Event::Marched { player, march } = event {
                hands.army(*player, march);
            }
        }
    }
}

/// Soldiers seen leaving a region.
fn gone(news: &[Event], region: RegionId) -> u32 {
    let leaving = news.iter().filter_map(|event| match event {
        Event::Marched { march, .. } if march.from == region => Some(march.troops),
        _ => None,
    });
    leaving.sum()
}

fn fought_over(news: &[Event], at: RegionId) -> bool {
    news.iter().any(|event| match event {
        Event::Taken { region, .. } | Event::Held { region, .. } => *region == at,
        _ => false,
    })
}

fn walk(marching: Res<Marching>, mut armies: Query<(&Walking, &mut Transform)>) {
    let part = marching.0.fraction();
    let eased = part * part * (3.0 - 2.0 * part);
    for (way, mut place) in &mut armies {
        place.translation = way.0.at(eased).extend(20.0);
    }
}

fn keep_size(
    eye: Single<&Projection, With<Eye>>,
    mut flags: Query<&mut Transform, With<KeepSize>>,
) {
    let Projection::Orthographic(flat) = *eye else { return };
    let size = Vec3::splat(flat.scale.powf(0.75) * 1.12);
    for mut flag in &mut flags {
        if flag.scale != size {
            flag.scale = size;
        }
    }
}
