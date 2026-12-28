/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.621627
+ Revised: 	2026/12/28 20:35:38.945052
*/

//! The number of soldiers on every region in sight, castles, and marching armies.

use crate::Drawing;
use crate::camera::Eye;
use crate::place::{Way, seat};
use crate::standards::{Pictures, draw_all, number_ink, shape};
use bevy::prelude::*;
use bromar_rules::{Army, Event, Game, Kind, Land, March, PlayerId, Stores, Works};
use bromar_ui_shared::desk::Marching;
use bromar_ui_shared::icons::{Icon, Icons};
use bromar_ui_shared::theme::Letters;
use bromar_ui_shared::{Choice, Desk, Page, Prefs, Stage, WorldMap};
use bromar_world::{Atlas, RegionId};

const INK: Color = Color::srgb(0.12, 0.08, 0.06);
const PALE: Color = Color::srgb(1.0, 0.97, 0.88);

/// Anything standing on the map.
#[derive(Component)]
#[require(KeepSize)]
struct Standing;

/// Grows less than the land when one comes closer.
#[derive(Component, Default)]
pub struct KeepSize;

/// An army on its way.
#[derive(Component)]
struct Walking(Vec<Way>);

pub fn build(app: &mut App) {
    app.add_systems(PreStartup, draw_all);
    let changed = resource_exists_and_changed::<Desk>
        .or_eager(state_changed::<Stage>)
        .or_eager(resource_changed::<Choice>)
        .or_eager(resource_changed::<Prefs>)
        .or_eager(resource_changed::<Page>)
        .or_eager(resource_changed::<WorldMap>);
    app.add_systems(Drawing, (stand.run_if(changed), walk, keep_size).chain());
}

/// The means to put things on the map.
#[derive(bevy::ecs::system::SystemParam)]
struct Hands<'w, 's> {
    commands: Commands<'w, 's>,
    pictures: Res<'w, Pictures>,
    letters: Res<'w, Letters>,
    icons: Res<'w, Icons>,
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
        let pole = self.flag(land.owner, land.troops.count(), place);
        // Who is there besides foot soldiers.
        let special = [Kind::Riders, Kind::Engines].into_iter();
        for (kind, height) in special.filter(|kind| land.troops.get(*kind) > 0).zip([32.0, 14.0]) {
            self.beside(pole, self.icons.of(kind.into()), Vec2::new(47.0, height));
        }
        if land.castle {
            self.beside(pole, self.pictures.castle.clone(), Vec2::new(-13.0, 6.0));
        }
        pole
    }

    /// An army that walks its whole way. There are two of it where it leaves the map at one side
    /// and comes back at the other.
    fn army(&mut self, (atlas, world): (&Atlas, &Game), (player, march): (PlayerId, &March)) {
        let hops = Way::through(atlas, &world.route(atlas, (player, march)));
        let most = hops.iter().map(Vec::len).max().unwrap_or(0);
        for copy in 0..most {
            let ways: Vec<Way> =
                hops.iter().filter_map(|ways| ways.get(copy).or(ways.first()).copied()).collect();
            let Some(first) = ways.first() else { continue };
            let pole = self.flag(Some(player), march.troops.count(), first.at(0.0));
            self.commands.entity(pole).insert(Walking(ways));
        }
    }

    /// What a region gives, below its flag.
    fn harvest(&mut self, pole: Entity, gives: Stores) {
        let font = self.letters.bold_of(13.0);
        for (left, icon, amount) in [(-7.0, Icon::Food, gives.food), (19.0, Icon::Gold, gives.gold)]
        {
            let picture = self.icons.of(icon);
            let sprite =
                Sprite { custom_size: Some(Vec2::splat(15.0)), ..Sprite::from_image(picture) };
            let place = Transform::from_xyz(left, -11.0, 0.003);
            self.commands.spawn((sprite, place, Pickable::IGNORE, ChildOf(pole)));
            for (colour, slip, height) in [(INK, 1.0, 0.003), (PALE, 0.0, 0.004)] {
                let text = (Text2d::new(amount.to_string()), font.clone(), TextColor(colour));
                let place = Transform::from_xyz(left + 12.0 + slip, -11.0 - slip, height);
                self.commands.spawn((text, place, Pickable::IGNORE, ChildOf(pole)));
            }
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
            let troops = Army::foot(bromar_rules::pace::FIRST_TROOPS);
            let home = Land { owner: Some(PlayerId(0)), troops, castle: true, ..Land::default() };
            hands.land(&map.0, (choice.0.home, &home));
        }
        None => {}
    }
}

fn stand_in_game(hands: &mut Hands, desk: &Desk, stage: Stage) {
    let atlas = &desk.table.atlas;
    let marching = stage == Stage::March;
    let sight = if marching { &desk.before } else { &desk.sight };
    let worked = desk.worked();
    for region in atlas.world.regions() {
        let Some(mut land) = sight.land(region).copied() else { continue };
        let leaving = if marching { gone(&desk.news, region) } else { desk.draft.leaving(region) };
        land.troops -= leaving;
        let pole = hands.land(atlas, (region, &land));
        if !marching && fought_over(&desk.news, region) {
            hands.beside(pole, hands.pictures.swords.clone(), Vec2::new(27.0, 5.0));
        }
        if marching {
            continue;
        }
        let works = land.works.or_else(|| desk.draft.works.get(&region).copied());
        if let Some(works) = works {
            let icon = if works == Works::Farm { Icon::Farm } else { Icon::Mine };
            hands.beside(pole, hands.icons.of(icon), Vec2::new(-13.0, 28.0));
        }
        if desk.plan().flag == Some(region) {
            hands.beside(pole, hands.icons.of(Icon::Flag), Vec2::new(16.0, 50.0));
        }
        if hands.prefs.0.harvest {
            hands.harvest(pole, worked.harvest(region));
        }
    }
    let world = desk.before.known_world();
    for event in desk.news.iter().filter(|_| marching) {
        if let Event::Marched { player, march } = event {
            hands.army((atlas, &world), (*player, march));
        }
    }
}

/// Soldiers seen leaving a region.
fn gone(news: &[Event], region: RegionId) -> Army {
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
        place.translation = along(&way.0, eased).extend(20.0);
    }
}

/// A point on a row of ways, each of them as quick to walk as the others.
fn along(ways: &[Way], part: f32) -> Vec2 {
    let mut left = part * ways.iter().map(|_| 1.0).sum::<f32>();
    for way in ways {
        if left <= 1.0 {
            return way.at(left);
        }
        left -= 1.0;
    }
    ways.last().map_or(Vec2::ZERO, |way| way.at(1.0))
}

/// How large something that keeps its size is, `scale` being how much land one dot shows.
pub fn size_at(scale: f32) -> f32 {
    scale.powf(0.75) * 1.12
}

fn keep_size(
    eye: Single<&Projection, With<Eye>>,
    mut flags: Query<&mut Transform, With<KeepSize>>,
) {
    let Projection::Orthographic(flat) = *eye else { return };
    let size = Vec3::splat(size_at(flat.scale));
    for mut flag in &mut flags {
        if flag.scale != size {
            flag.scale = size;
        }
    }
}
