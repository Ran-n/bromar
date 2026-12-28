/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 16:00:21.199731
+ Revised: 	2026/12/28 16:50:06.397139
*/

//! What the graphics card needs to draw the map (`map.wgsl`): the dots with their regions, the
//! hills and shallows, and how each region looks now.

use crate::brush::Brush;
use crate::ground::{Coat, Ground, Outline};
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat,
};
use bevy::shader::ShaderRef;
use bevy::sprite_render::{Material2d, Material2dPlugin};
use bromar_storage::Look;

/// Room for the regions of any world.
pub const MOST: usize = 136;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Canvas {
    #[uniform(0)]
    paint: Paint,
    #[texture(1, sample_type = "u_int")]
    marks: Handle<Image>,
    #[texture(2)]
    #[sampler(3)]
    relief: Handle<Image>,
    #[texture(4)]
    ways: Handle<Image>,
}

#[derive(ShaderType, Clone)]
struct Paint {
    /// The open sea, and the dots of the screen in one point of the desktop.
    sea: Vec4,
    /// The look, whether it is dark, and how many regions there are.
    kind: UVec4,
    /// The colour of each region's holder, and its [traits].
    coats: [Vec4; MOST],
}

impl Material2d for Canvas {
    fn fragment_shader() -> ShaderRef {
        "embedded://bromar_ui_board/map.wgsl".into()
    }
}

pub fn build(app: &mut App) {
    embedded_asset!(app, "map.wgsl");
    app.add_plugins(Material2dPlugin::<Canvas>::default());
}

impl Canvas {
    pub fn new(ground: &Ground, images: &mut Assets<Image>) -> Self {
        let paint = Paint { sea: Vec4::ONE, kind: UVec4::ZERO, coats: [Vec4::ZERO; MOST] };
        let [marks, relief, ways] = pictures(ground).map(|picture| images.add(picture));
        Self { paint, marks, relief, ways }
    }

    /// Lays out the same land divided in another way.
    pub fn divide(&mut self, ground: &Ground, images: &mut Assets<Image>) {
        [self.marks, self.relief, self.ways] = pictures(ground).map(|picture| images.add(picture));
    }

    pub fn colour(&mut self, coats: &[Coat], brush: Brush) {
        self.paint.sea = Vec3::from(brush.open_sea()).extend(self.paint.sea.w);
        let look = match brush.look {
            Look::Painted => 0,
            Look::OldAtlas => 1,
            Look::WarRoom => 2,
        };
        let count = u32::try_from(coats.len()).unwrap_or(0);
        self.paint.kind = UVec4::new(look, u32::from(brush.dark), count, 0);
        for (place, coat) in self.paint.coats.iter_mut().zip(coats) {
            *place = Vec3::from(coat.colour).extend(traits(coat));
        }
    }

    /// How many dots of the screen make one point of the desktop.
    pub fn density(&self) -> f32 {
        self.paint.sea.w
    }

    pub fn set_density(&mut self, density: f32) {
        self.paint.sea.w = density;
    }
}

/// Whatever is no colour, as one number.
fn traits(coat: &Coat) -> f32 {
    let outline = match coat.outline {
        Outline::None => 0,
        Outline::Chosen => 1,
        Outline::InReach => 2,
    };
    f32::from(u16::from(coat.holder) + 256 * u16::from(coat.dark) + 512 * outline)
}

fn pictures(ground: &Ground) -> [Image; 3] {
    let side = |dots: usize| u32::try_from(dots).unwrap_or(1);
    let picture = |(width, height), bytes, format| {
        let size = Extent3d { width: side(width), height: side(height), depth_or_array_layers: 1 };
        let usage = RenderAssetUsages::RENDER_WORLD;
        let mut picture = Image::new(size, TextureDimension::D2, bytes, format, usage);
        picture.sampler = ImageSampler::linear();
        picture
    };
    [
        picture(ground.fine(), ground.marks(), TextureFormat::Rg8Uint),
        picture(ground.small(), ground.relief(), TextureFormat::Rg8Unorm),
        picture(ground.fine(), ground.ways(), TextureFormat::R8Unorm),
    ]
}
