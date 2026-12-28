/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.446103
+ Revised: 	2026/12/28 02:02:28.195945
*/

//! Buttons, and the layers they lie on.

use crate::theme::{Fill, Letters, Role, Style, Theme};
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

/// What a button is coloured with when nobody points at it.
#[derive(Component, Clone, Copy)]
pub struct Rest(pub Role);

pub fn build(app: &mut App) {
    app.add_systems(Update, colour_buttons);
}

/// A layer over the whole screen with its content in the middle.
#[must_use]
pub fn whole_screen() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

/// A button without anything on it.
pub fn button(commands: &mut Commands, parent: Entity, rest: Role) -> Entity {
    let node = Node {
        min_height: px(48),
        padding: UiRect::axes(px(16), px(9)),
        column_gap: px(12),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(9)),
        ..default()
    };
    let look = (Rest(rest), Fill(rest), BackgroundColor(Color::NONE));
    commands.spawn((Button, Hovered::default(), node, look, ChildOf(parent))).id()
}

/// A button that says something.
pub fn worded(
    commands: &mut Commands,
    parent: Entity,
    letters: &Letters,
    (rest, words): (Role, &str),
) -> Entity {
    let one = button(commands, parent, rest);
    let ink = if rest == Role::Accent { Role::AccentInk } else { Role::Ink };
    commands.spawn((Text::new(words), letters.style(Style::Strong, ink), ChildOf(one)));
    one
}

/// A smaller button, for rows of them.
pub fn small(
    commands: &mut Commands,
    parent: Entity,
    letters: &Letters,
    (rest, words): (Role, &str),
) -> Entity {
    let one = button(commands, parent, rest);
    let node = Node {
        min_height: px(36),
        min_width: px(36),
        padding: UiRect::axes(px(11), px(5)),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        border_radius: BorderRadius::all(px(8)),
        ..default()
    };
    let (style, ink) = match rest {
        Role::Accent => (Style::SmallStrong, Role::AccentInk),
        _ => (Style::Small, Role::Ink),
    };
    commands.entity(one).insert(node);
    commands.spawn((Text::new(words), letters.style(style, ink), ChildOf(one)));
    one
}

type Touched = Or<(Changed<Hovered>, Changed<Rest>)>;

fn colour_buttons(
    theme: Res<Theme>,
    mut buttons: Query<(&Rest, &Hovered, &mut Fill, &mut BackgroundColor), Touched>,
) {
    for (rest, hovered, mut fill, mut colour) in &mut buttons {
        fill.0 = rest.0;
        let plain = theme.role(rest.0);
        let pointed = plain.mix(&theme.ink, 0.16);
        colour.0 = if hovered.get() { pointed } else { plain };
    }
}
