/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.897524
+ Revised: 	2026/12/27 21:30:49.897524
*/

//! What every panel is made with.

use bevy::ecs::system::IntoObserverSystem;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_rules::PlayerId;
use bromar_ui_shared::button::{small, worded};
use bromar_ui_shared::theme::{Letters, Role, Style, sheet};
use bromar_ui_shared::{Desk, Speech, colour_of};
use std::fmt::Display;

/// A panel that is laid out anew at every change.
#[derive(Component)]
pub struct Panel;

pub fn clear(old: Query<Entity, With<Panel>>, mut commands: Commands) {
    old.iter().for_each(|old| commands.entity(old).despawn());
}

/// The means to lay out a panel.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Kit<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub letters: Res<'w, Letters>,
    pub speech: Res<'w, Speech>,
}

/// Lays children out in a column.
pub fn column(gap: f32) -> Node {
    Node { flex_direction: FlexDirection::Column, row_gap: px(gap), ..default() }
}

/// Lays children out in a row.
pub fn row(gap: f32) -> Node {
    Node {
        align_items: AlignItems::Center,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(gap),
        row_gap: px(6),
        ..default()
    }
}

impl Kit<'_, '_> {
    /// A new panel. The node says where it is.
    pub fn panel(&mut self, node: Node) -> Entity {
        let node = Node { padding: UiRect::all(px(16)), ..node };
        self.commands.spawn((Panel, sheet(node))).id()
    }

    pub fn group(&mut self, parent: Entity, node: Node) -> Entity {
        self.commands.spawn((node, ChildOf(parent))).id()
    }

    pub fn text(&mut self, parent: Entity, words: impl Into<String>, (style, role): (Style, Role)) {
        let look = self.letters.style(style, role);
        self.commands.spawn((Text::new(words.into()), look, ChildOf(parent)));
    }

    /// Something the game says, with values in it.
    pub fn say(
        &mut self,
        parent: Entity,
        (words, values): (Words, &[&dyn Display]),
        look: (Style, Role),
    ) {
        let words = self.speech.say_with(words, values);
        self.text(parent, words, look);
    }

    /// A large button for the one thing that matters most.
    pub fn main_button<M: 'static>(
        &mut self,
        parent: Entity,
        words: &str,
        action: impl IntoObserverSystem<Activate, M>,
    ) {
        let one = worded(&mut self.commands, parent, &self.letters, (Role::Accent, words));
        self.commands.entity(one).observe(action);
    }

    pub fn button<M: 'static>(
        &mut self,
        parent: Entity,
        (role, words): (Role, &str),
        action: impl IntoObserverSystem<Activate, M>,
    ) {
        let one = small(&mut self.commands, parent, &self.letters, (role, words));
        self.commands.entity(one).observe(action);
    }

    /// A button that does something with the game.
    pub fn act(
        &mut self,
        parent: Entity,
        look: (Role, &str),
        action: impl Fn(&mut Desk) + Send + Sync + 'static,
    ) {
        self.button(parent, look, move |_: On<Activate>, mut desk: ResMut<Desk>| action(&mut desk));
    }

    /// A little square in the colour of a player.
    pub fn swatch(&mut self, parent: Entity, player: Option<PlayerId>) {
        let node = Node {
            width: px(16),
            height: px(16),
            flex_shrink: 0.0,
            border_radius: BorderRadius::all(px(4)),
            ..default()
        };
        self.commands.spawn((node, BackgroundColor(colour_of(player)), ChildOf(parent)));
    }
}
