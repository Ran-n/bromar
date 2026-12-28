/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.621627
+ Revised: 	2026/12/28 12:11:18.361640
*/

//! The number of soldiers on every region in sight, castles, and marching armies.

use crate::camera::Eye;
use crate::place::{Way, seat};
use crate::standards::{Pictures, draw_all, number_ink, shape};
use bevy::prelude::*;
use bromar_rules::{Event, Land, March, PlayerId};
use bromar_ui_shared::desk::Marching;
use bromar_ui_shared::theme::Letters;
use bromar_ui_shared::{Choice, Desk, Page, Prefs, Stage, WorldMap};
use bromar_world::{Atlas, RegionId};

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
        .or_eager(state_changed::<Stage>)
        .or_eager(resource_changed::<Choice>)
        .or_eager(resource_changed::<Prefs>)
        .or_eager(resource_changed::<Page>)
        .or_eager(resource_changed::<WorldMap>);
    app.add_systems(PostUpdate, (stand.run_if(changed), walk, keep_size).chain());
}

/// The means to put things on the map.
#[derive(bevy::ecs::system::SystemParam)]
struct Hands<'w, 's> {
    commands: Commands<'w, 's>,
    pictures: Res<'w, Pictures>,
    letters: Res<'w, Letters>,
    prefs: Res<'w, Prefs>,
}

impl Hands<'_, '_> {
    /// Puts up a standard with a number, its foot at the place.
    fn flag(&mut self, owner: Option<PlayerId>, troops: u32, place: Vec2) -> Entity {
        let look = self.prefs.0.look;
        let shape = shape(look);
        let picture = self.pictures.standard(look, owner);
        let size = Some(Vec2::splat(shape.size));
        let sprite = Sprite { custom_size: size, ..Sprite::from_image(picture) };
        let height = 10.0 - place.y * 0.001;
        let pole = Transform::from_translation(place.extend(height));
        let pole = self.commands.spawn((Standing, pole, Visibility::default())).id();
        let cloth = Transform::from_translation(shape.picture.extend(0.001));
        self.commands.spawn((sprite, cloth, Pickable::IGNORE, ChildOf(pole)));
        // Three figures need smaller ones.
        let font = self.letters.bold_of(if troops > 99 { 13.0 } else { 17.0 });
        let number = Transform::from_translation(shape.number.extend(0.002));
        let text = (Text2d::new(troops.to_string()), font, TextColor(number_ink(look, owner)));
        self.commands.spawn((text, number, Pickable::IGNORE, ChildOf(pole)));
        pole
    }

    fn beside(&mut self, pole: Entity, picture: Handle<Image>, place: Vec2) {
        let sprite = Sprite { custom_size: Some(Vec2::splat(24.0)), ..Sprite::from_image(picture) };
        let place = Transform::from_translation(place.extend(0.0));
        self.commands.spawn((sprite, place, Pickable::IGNORE, ChildOf(pole)));
    }

    fn land(&mut self, atlas: &Atlas, (region, land): (RegionId, &Land)) -> Entity {
        let place = seat(atlas, region) - Vec2::new(8.0, 14.0);
        let pole = self.flag(land.owner, land.troops, place);
        if land.castle {
            self.beside(pole, self.pictures.castle.clone(), Vec2::new(-13.0, 6.0));
        }
        pole
    }

    fn army(&mut self, atlas: &Atlas, (player, march): (PlayerId, &March)) {
        for way in Way::between(atlas, march.from, march.to) {
            let pole = self.flag(Some(player), march.troops, way.at(0.0));
            self.commands.entity(pole).insert(Walking(way));
        }
    }
}

fn stand(
    old: Query<Entity, With<Standing>>,
    now: (Res<State<Stage>>, Res<Page>, Res<WorldMap>, Res<Choice>),
    desk: Option<Res<Desk>>,
    mut hands: Hands,
) {
    let (stage, page, map, choice) = now;
    old.iter().for_each(|old| hands.commands.entity(old).despawn());
    match desk.filter(|_| *stage.get() != Stage::Start) {
        Some(desk) => stand_in_game(&mut hands, &desk, *stage.get()),
        // The map of the world just chosen is unfolded in the next frame.
        None if *page == Page::NewGame && map.0.world == choice.0.home.world() => {
            let troops = bromar_rules::pace::FIRST_TROOPS;
            let home = Land { owner: Some(PlayerId(0)), troops, castle: true };
            hands.land(&map.0, (choice.0.home, &home));
        }
        None => {}
    }
}

fn stand_in_game(hands: &mut Hands, desk: &Desk, stage: Stage) {
    let atlas = &desk.table.atlas;
    let marching = stage == Stage::March;
    let sight = if marching { &desk.before } else { &desk.sight };
    for region in atlas.world.regions() {
        let Some(mut land) = sight.land(region).copied() else { continue };
        let leaving = if marching { gone(&desk.news, region) } else { desk.draft.leaving(region) };
        land.troops = land.troops.saturating_sub(leaving);
        let pole = hands.land(atlas, (region, &land));
        if !marching && fought_over(&desk.news, region) {
            hands.beside(pole, hands.pictures.swords.clone(), Vec2::new(12.0, -8.0));
        }
    }
    for event in desk.news.iter().filter(|_| marching) {
        if let Event::Marched { player, march } = event {
            hands.army(atlas, (*player, march));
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
