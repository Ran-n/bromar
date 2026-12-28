/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.717512
+ Revised: 	2026/12/28 20:35:38.992571
*/

//! The land on screen, and the clicks on it.

use crate::Drawing;
use crate::brush::Brush;
use crate::canvas::Canvas;
use crate::ground::{Coat, Ground, Outline};
use crate::place::region_at;
use bevy::prelude::*;
use bevy::sprite::{SpritePickingMode, SpritePickingSettings};
use bromar_rivals::Table;
use bromar_ui_shared::theme::Theme;
use bromar_ui_shared::{Choice, Desk, Page, Prefs, Stage, WorldMap, colour_of};
use bromar_world::{RegionId, World};

/// The ground and the canvas it is drawn on.
#[derive(Resource)]
struct Painter {
    /// The division that the ground has now.
    world: World,
    ground: Ground,
    canvas: Handle<Canvas>,
    /// What is on the canvas now.
    shown: Option<(World, Vec<Coat>, Brush)>,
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
    app.add_systems(Drawing, (paint, fit).chain());
}

#[expect(clippy::cast_precision_loss, reason = "a map is a few thousand dots wide")]
fn lay_out(
    map: Res<WorldMap>,
    (mut images, mut canvases): (ResMut<Assets<Image>>, ResMut<Assets<Canvas>>),
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let ground = Ground::new(&map.0);
    let canvas = canvases.add(Canvas::new(&ground, &mut images));
    let size = Vec2::new(map.0.width as f32, map.0.height as f32);
    let sheet = meshes.add(Rectangle::from_size(size));
    commands.spawn((
        Mesh2d(sheet),
        MeshMaterial2d(canvas.clone()),
        Transform::from_xyz(0.0, 0.0, -1.0),
    ));
    // Clear glass over the map, because only sprites feel the pointer.
    commands
        .spawn((Sprite::from_color(Color::NONE, size), Pickable::default()))
        .observe(|_: On<PointerPress>, mut dragged: ResMut<Dragged>| dragged.0 = false)
        .observe(click);
    commands.insert_resource(Painter { world: map.0.world, ground, canvas, shown: None });
}

/// Keeps lines equally wide on screens with small dots.
fn fit(
    painter: Res<Painter>,
    camera: Single<&Camera, With<Camera2d>>,
    mut canvases: ResMut<Assets<Canvas>>,
) {
    let density = camera.target_scaling_factor().unwrap_or(1.0);
    let old = canvases.get(&painter.canvas).map(Canvas::density);
    if old.is_some_and(|old| (old - density).abs() > 0.001)
        && let Some(mut canvas) = canvases.get_mut(&painter.canvas)
    {
        canvas.set_density(density);
    }
}

fn click(
    click: On<PointerClick>,
    state: (Res<State<Stage>>, Res<Page>, Res<Dragged>, Res<WorldMap>),
    mut choice: ResMut<Choice>,
    desk: Option<ResMut<Desk>>,
) {
    let (stage, page, dragged, map) = state;
    let place = click.event().hit.position.map(Vec3::truncate);
    let Some(region) = place.and_then(|place| region_at(&map.0, place)) else { return };
    if dragged.0 {
        return;
    }
    match (stage.get(), *page, desk) {
        (Stage::Start, Page::NewGame, _) => choice.0.home = region,
        (Stage::Orders, Page::Table, Some(mut desk))
            if click.event().button == PointerButton::Secondary =>
        {
            desk.point_at(region);
        }
        (Stage::Orders, Page::Table, Some(mut desk)) => desk.click(region),
        _ => {}
    }
}

/// What the look of the map depends on.
type Now<'w> = (
    Res<'w, State<Stage>>,
    (Res<'w, Theme>, Res<'w, Prefs>),
    (Res<'w, Choice>, Res<'w, WorldMap>),
    Option<Res<'w, Desk>>,
);

/// Paints the map again when any region should look different.
fn paint(
    now: Now,
    mut painter: ResMut<Painter>,
    (mut images, mut canvases): (ResMut<Assets<Image>>, ResMut<Assets<Canvas>>),
    mut commands: Commands,
) {
    let (stage, (theme, prefs), (choice, map), desk) = now;
    let changed = desk.as_ref().is_some_and(|desk| desk.is_changed());
    let looks = theme.is_changed() || prefs.is_changed();
    let still = painter.shown.is_some() && !map.is_changed();
    if still && !changed && !stage.is_changed() && !looks && !choice.is_changed() {
        return;
    }
    let world = map.0.world;
    let coats: Vec<Coat> = match desk.as_ref().filter(|_| *stage.get() != Stage::Start) {
        Some(desk) if desk.table.game.world == world => {
            world.regions().map(|region| coat(desk, *stage.get(), region)).collect()
        }
        // The map of that game is unfolded in the next frame.
        Some(_) => return,
        None => world.regions().map(|region| open_coat(region, choice.0.home)).collect(),
    };
    let brush = Brush { look: prefs.0.look, dark: theme.dark };
    let wanted = Some((world, coats, brush));
    if painter.shown == wanted {
        return;
    }
    let painter = &mut *painter;
    let Some(mut canvas) = canvases.get_mut(&painter.canvas) else { return };
    if painter.world != world {
        painter.ground.divide(world);
        canvas.divide(&painter.ground, &mut images);
        painter.world = world;
    }
    painter.shown = wanted;
    let Some((_, coats, brush)) = &painter.shown else { return };
    // Beyond the map lies the same sea.
    let sea = brush.open_sea().map(|part| part / 255.0);
    commands.insert_resource(ClearColor(Color::srgb(sea[0], sea[1], sea[2])));
    canvas.colour(coats, *brush);
}

/// A region before the game begins, when nothing is hidden and nobody holds anything.
fn open_coat(region: RegionId, home: RegionId) -> Coat {
    let home = region == home;
    let owner = home.then_some(Table::ME);
    let outline = if home { Outline::Chosen } else { Outline::None };
    Coat { colour: bytes_of(owner), holder: u8::from(home), dark: false, outline }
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
    Coat { colour: bytes_of(land.owner), holder, dark: false, outline }
}

/// The colour of a holder, from 0 to 255.
fn bytes_of(owner: Option<bromar_rules::PlayerId>) -> [f32; 3] {
    let colour = colour_of(owner).to_srgba();
    [colour.red, colour.green, colour.blue].map(|part| part * 255.0)
}
