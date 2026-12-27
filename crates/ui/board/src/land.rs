/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.717512
+ Revised: 	2026/12/27 21:30:49.717512
*/

//! The land on screen, and the clicks on it.

use crate::ground::{Coat, Ground, OPEN_SEA, Outline};
use crate::place::region_at;
use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::{SpritePickingMode, SpritePickingSettings};
use bromar_rivals::Table;
use bromar_ui_shared::theme::Theme;
use bromar_ui_shared::{Desk, Homes, Stage, WorldMap, colour_of};
use bromar_world::RegionId;

/// The painted ground and the picture it goes to.
#[derive(Resource)]
struct Painter {
    ground: Ground,
    picture: Handle<Image>,
    /// What is on the picture now.
    shown: Option<(Vec<Coat>, f32)>,
}

/// Whether the pointer moved the map since it was pressed, so that letting go is no click.
#[derive(Resource, Default)]
pub struct Dragged(pub bool);

pub fn build(app: &mut App) {
    app.init_resource::<Dragged>();
    app.insert_resource(SpritePickingSettings {
        picking_mode: SpritePickingMode::BoundingBox,
        ..default()
    });
    app.add_systems(Startup, lay_out);
    app.add_systems(PostUpdate, paint);
}

fn lay_out(map: Res<WorldMap>, mut images: ResMut<Assets<Image>>, mut commands: Commands) {
    let ground = Ground::new(&map.0);
    let side = |dots: usize| u32::try_from(dots).unwrap_or(1);
    let size =
        Extent3d { width: side(map.0.width), height: side(map.0.height), depth_or_array_layers: 1 };
    let picture = images.add(Image::new_fill(
        size,
        TextureDimension::D2,
        &[60, 90, 110, 255],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    ));
    commands
        .spawn((Sprite::from_image(picture.clone()), Pickable::default()))
        .observe(|_: On<PointerPress>, mut dragged: ResMut<Dragged>| dragged.0 = false)
        .observe(click);
    commands.insert_resource(Painter { ground, picture, shown: None });
}

fn click(
    click: On<PointerClick>,
    state: (Res<State<Stage>>, Res<Dragged>, Res<WorldMap>),
    mut homes: ResMut<Homes>,
    desk: Option<ResMut<Desk>>,
) {
    let (stage, dragged, map) = state;
    let place = click.event().hit.position.map(Vec3::truncate);
    let Some(region) = place.and_then(|place| region_at(&map.0, place)) else { return };
    if dragged.0 {
        return;
    }
    match (stage.get(), desk) {
        (Stage::Start, _) => homes.home = region,
        (Stage::Orders, Some(mut desk)) if click.event().button == PointerButton::Secondary => {
            desk.point_at(region);
        }
        (Stage::Orders, Some(mut desk)) => desk.click(region),
        _ => {}
    }
}

/// What the look of the map depends on.
type Now<'w> = (Res<'w, State<Stage>>, Res<'w, Theme>, Res<'w, Homes>, Option<Res<'w, Desk>>);

/// Paints the map again when any region should look different.
fn paint(
    now: Now,
    mut painter: ResMut<Painter>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    let (stage, theme, homes, desk) = now;
    let changed = desk.as_ref().is_some_and(|desk| desk.is_changed());
    let still = painter.shown.is_some();
    if still && !changed && !stage.is_changed() && !theme.is_changed() && !homes.is_changed() {
        return;
    }
    let coats: Vec<Coat> = match desk.as_ref().filter(|_| *stage.get() != Stage::Start) {
        Some(desk) => RegionId::all().map(|region| coat(desk, *stage.get(), region)).collect(),
        None => RegionId::all().map(|region| open_coat(region, homes.home)).collect(),
    };
    let light = if *theme == Theme::DARK { 0.84 } else { 1.0 };
    let wanted = Some((coats, light));
    if painter.shown == wanted {
        return;
    }
    painter.shown = wanted;
    let Some((coats, light)) = &painter.shown else { return };
    let Ok(coats) = <&[Coat; bromar_world::REGIONS.len()]>::try_from(coats.as_slice()) else {
        return;
    };
    // Beyond the map lies the same sea.
    let sea = OPEN_SEA.map(|part| part / 255.0 * light);
    commands.insert_resource(ClearColor(Color::srgb(sea[0], sea[1], sea[2])));
    let bytes = painter.ground.paint(coats, *light);
    if let Some(mut picture) = images.get_mut(&painter.picture) {
        picture.data = Some(bytes);
    }
}

/// A region before the game begins, when nothing is hidden and nobody holds anything.
fn open_coat(region: RegionId, home: RegionId) -> Coat {
    let home = region == home;
    let owner = home.then_some(Table::ME);
    let outline = if home { Outline::Chosen } else { Outline::None };
    Coat { colour: soft(owner), holder: u8::from(home), dark: false, outline }
}

fn coat(desk: &Desk, stage: Stage, region: RegionId) -> Coat {
    let sight = if stage == Stage::March { &desk.before } else { &desk.sight };
    let Some(land) = sight.land(region) else {
        return Coat { colour: [0.0; 3], holder: u8::MAX, dark: true, outline: Outline::None };
    };
    let near = || {
        let from = desk.chosen.filter(|from| desk.owns(*from))?;
        let reach = desk.table.game.reach(&desk.table.atlas, Table::ME, from);
        reach.contains(&region).then_some(Outline::InReach)
    };
    let outline = match stage {
        Stage::Orders if desk.chosen == Some(region) => Outline::Chosen,
        Stage::Orders => near().unwrap_or(Outline::None),
        _ => Outline::None,
    };
    let holder = land.owner.map_or(u8::MAX - 1, |owner| owner.0);
    Coat { colour: soft(land.owner), holder, dark: false, outline }
}

/// The colour of a holder, as if painted on paper.
fn soft(owner: Option<bromar_rules::PlayerId>) -> [f32; 3] {
    let colour = colour_of(owner).to_srgba();
    let share = if owner.is_some() { 0.72 } else { 1.0 };
    let paper = [226.0, 212.0, 176.0];
    let parts = [colour.red, colour.green, colour.blue];
    std::array::from_fn(|part| parts[part] * 255.0 * share + paper[part] * (1.0 - share))
}
