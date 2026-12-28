/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:52.005819
+ Revised: 	2026/12/28 12:11:18.917692
*/

//! Colours and letters for every look, light and dark.

use bevy::prelude::*;
use bevy::text::FontSource;
use bevy::window::WindowTheme;
use bromar_storage::{Look, Scheme};

use crate::Prefs;

/// Whether the screen is light or dark in the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shade {
    Light,
    Dark,
}

/// The colours in use.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    /// Whether it is a dark one.
    pub dark: bool,
    pub paper: Color,
    pub ink: Color,
    pub faint: Color,
    pub accent: Color,
    pub accent_ink: Color,
    pub raised: Color,
    /// For what went wrong.
    pub alarm: Color,
}

impl Theme {
    /// The colours of a look.
    #[must_use]
    pub const fn of(look: Look, shade: Shade) -> Self {
        match (look, shade) {
            (Look::Painted, Shade::Light) => Self::PAINTED,
            (Look::Painted, Shade::Dark) => Self::PAINTED_DARK,
            (Look::OldAtlas, Shade::Light) => Self::ATLAS,
            (Look::OldAtlas, Shade::Dark) => Self::ATLAS_DARK,
            (Look::WarRoom, Shade::Light) => Self::WAR_ROOM,
            (Look::WarRoom, Shade::Dark) => Self::WAR_ROOM_DARK,
        }
    }

    const PAINTED: Self = Self {
        dark: false,
        paper: Color::srgba(0.965, 0.945, 0.895, 0.96),
        ink: Color::srgb(0.17, 0.13, 0.09),
        faint: Color::srgb(0.36, 0.31, 0.24),
        accent: Color::srgb(0.58, 0.24, 0.16),
        accent_ink: Color::srgb(0.99, 0.98, 0.94),
        raised: Color::srgba(0.86, 0.82, 0.73, 1.0),
        alarm: Color::srgb(0.66, 0.10, 0.07),
    };
    const PAINTED_DARK: Self = Self {
        dark: true,
        paper: Color::srgba(0.105, 0.098, 0.082, 0.95),
        ink: Color::srgb(0.95, 0.92, 0.85),
        faint: Color::srgb(0.74, 0.70, 0.62),
        accent: Color::srgb(0.93, 0.66, 0.42),
        accent_ink: Color::srgb(0.13, 0.08, 0.05),
        raised: Color::srgba(0.22, 0.205, 0.17, 1.0),
        alarm: Color::srgb(0.99, 0.57, 0.49),
    };

    const ATLAS: Self = Self {
        dark: false,
        paper: Color::srgba(0.953, 0.905, 0.800, 0.97),
        ink: Color::srgb(0.21, 0.13, 0.07),
        faint: Color::srgb(0.38, 0.28, 0.18),
        accent: Color::srgb(0.50, 0.15, 0.11),
        accent_ink: Color::srgb(0.99, 0.96, 0.89),
        raised: Color::srgba(0.865, 0.790, 0.645, 1.0),
        alarm: Color::srgb(0.62, 0.07, 0.05),
    };
    const ATLAS_DARK: Self = Self {
        dark: true,
        paper: Color::srgba(0.140, 0.105, 0.075, 0.96),
        ink: Color::srgb(0.94, 0.87, 0.73),
        faint: Color::srgb(0.75, 0.66, 0.52),
        accent: Color::srgb(0.90, 0.60, 0.38),
        accent_ink: Color::srgb(0.13, 0.07, 0.03),
        raised: Color::srgba(0.250, 0.190, 0.132, 1.0),
        alarm: Color::srgb(0.98, 0.55, 0.46),
    };
    const WAR_ROOM: Self = Self {
        dark: false,
        paper: Color::srgba(0.935, 0.955, 0.970, 0.96),
        ink: Color::srgb(0.06, 0.11, 0.16),
        faint: Color::srgb(0.27, 0.35, 0.42),
        accent: Color::srgb(0.03, 0.36, 0.48),
        accent_ink: Color::srgb(0.97, 0.99, 1.0),
        raised: Color::srgba(0.800, 0.855, 0.895, 1.0),
        alarm: Color::srgb(0.70, 0.08, 0.10),
    };
    const WAR_ROOM_DARK: Self = Self {
        dark: true,
        paper: Color::srgba(0.055, 0.085, 0.115, 0.94),
        ink: Color::srgb(0.87, 0.92, 0.96),
        faint: Color::srgb(0.60, 0.69, 0.76),
        accent: Color::srgb(0.98, 0.78, 0.38),
        accent_ink: Color::srgb(0.09, 0.07, 0.03),
        raised: Color::srgba(0.120, 0.172, 0.222, 1.0),
        alarm: Color::srgb(1.0, 0.56, 0.52),
    };

    /// The colour of a role.
    #[must_use]
    pub const fn role(&self, role: Role) -> Color {
        match role {
            Role::Paper => self.paper,
            Role::Ink => self.ink,
            Role::Faint => self.faint,
            Role::Accent => self.accent,
            Role::AccentInk => self.accent_ink,
            Role::Raised => self.raised,
            Role::Alarm => self.alarm,
        }
    }
}

/// What a colour is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Paper,
    Ink,
    Faint,
    Accent,
    AccentInk,
    Raised,
    Alarm,
}

/// Fills a box with the colour of a role.
#[derive(Component, Clone, Copy, Debug)]
pub struct Fill(pub Role);

/// Writes in the colour of a role.
#[derive(Component, Clone, Copy, Debug)]
pub struct Written(pub Role);

/// The letters of the game.
#[derive(Resource, Clone)]
pub struct Letters {
    pub plain: Handle<Font>,
    pub bold: Handle<Font>,
    /// Every letter equally wide, for keys. It has only those of ASCII.
    pub even: Handle<Font>,
}

/// How a text looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    /// The name of the game.
    Name,
    Title,
    Strong,
    Body,
    Small,
    /// For small writing on the accent, where thin letters are hard to read.
    SmallStrong,
}

impl Letters {
    /// Everything a text needs besides its words.
    #[must_use]
    pub fn style(&self, style: Style, role: Role) -> impl Bundle + use<> {
        let (font, size) = match style {
            Style::Name => (&self.bold, 84.0),
            Style::Title => (&self.bold, 26.0),
            Style::Strong => (&self.bold, 17.0),
            Style::Body => (&self.plain, 16.0),
            Style::Small => (&self.plain, 14.5),
            Style::SmallStrong => (&self.bold, 14.5),
        };
        let font = FontSource::Handle(font.clone());
        (TextFont { font, font_size: FontSize::Px(size), ..default() }, Written(role))
    }
}

impl Letters {
    /// Letters equally wide, for keys.
    #[must_use]
    pub fn even_of(&self, size: f32) -> TextFont {
        let font = FontSource::Handle(self.even.clone());
        TextFont { font, font_size: FontSize::Px(size), ..default() }
    }

    /// Bold letters of any size, for writing on the map.
    #[must_use]
    pub fn bold_of(&self, size: f32) -> TextFont {
        let font = FontSource::Handle(self.bold.clone());
        TextFont { font, font_size: FontSize::Px(size), ..default() }
    }
}

/// The rounded sheet that texts stand on.
#[must_use]
pub fn sheet(mut node: Node) -> impl Bundle {
    node.border_radius = BorderRadius::all(px(12));
    (node, Fill(Role::Paper), BackgroundColor(Color::NONE))
}

pub fn build(app: &mut App) {
    app.insert_resource(Theme::of(Look::Painted, Shade::Dark));
    app.add_systems(PreStartup, load_letters);
    app.add_systems(PreUpdate, follow_system);
    app.add_systems(PostUpdate, (fill, write).before(bevy::ui::UiSystems::Prepare));
}

fn load_letters(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let plain = include_bytes!("../../../../assets/fonts/FiraSans-Regular.ttf");
    let bold = include_bytes!("../../../../assets/fonts/FiraSans-Bold.ttf");
    let even = include_bytes!("../../../../assets/fonts/FiraMono-subset.ttf");
    commands.insert_resource(Letters {
        plain: fonts.add(Font::from_bytes(plain.to_vec())),
        bold: fonts.add(Font::from_bytes(bold.to_vec())),
        even: fonts.add(Font::from_bytes(even.to_vec())),
    });
}

/// Without a word from the system it stays as it is.
fn follow_system(windows: Query<&Window>, prefs: Res<Prefs>, mut theme: ResMut<Theme>) {
    let system = windows.iter().find_map(|window| window.window_theme);
    let dark = match (prefs.0.scheme, system) {
        (Scheme::Light, _) | (Scheme::System, Some(WindowTheme::Light)) => false,
        (Scheme::Dark, _) | (Scheme::System, Some(WindowTheme::Dark)) => true,
        (Scheme::System, None) => theme.dark,
    };
    theme.set_if_neq(Theme::of(prefs.0.look, if dark { Shade::Dark } else { Shade::Light }));
}

fn fill(theme: Res<Theme>, mut boxes: Query<(Ref<Fill>, &mut BackgroundColor)>) {
    for (fill, mut colour) in &mut boxes {
        if theme.is_changed() || fill.is_changed() {
            colour.0 = theme.role(fill.0);
        }
    }
}

fn write(theme: Res<Theme>, mut texts: Query<(Ref<Written>, &mut TextColor)>) {
    for (written, mut colour) in &mut texts {
        if theme.is_changed() || written.is_changed() {
            colour.0 = theme.role(written.0);
        }
    }
}
