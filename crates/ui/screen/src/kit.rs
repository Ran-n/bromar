/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.897524
+ Revised: 	2026/12/29 11:17:43.340513
*/

//! What every panel is made with.

use bevy::ecs::system::IntoObserverSystem;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, ScrollArea};
use bromar_language::{Language, Text as Words};
use bromar_rules::PlayerId;
use bromar_storage::Settings;
use bromar_ui_shared::button::{button, small, whole_screen, worded};
use bromar_ui_shared::flags::Flags;
use bromar_ui_shared::icons::{Icon, Icons};
use bromar_ui_shared::languages::named;
use bromar_ui_shared::theme::{Fill, Letters, Role, Style, sheet};
use bromar_ui_shared::{Desk, Page, Prefs, Speech, colour_of};
use std::collections::HashMap;
use std::fmt::Display;

/// A panel that is laid out anew at every change.
#[derive(Component)]
pub struct Panel;

/// A part that rolls when it needs more room than there is.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Roll {
    Games,
    Help,
    News,
    Realm,
    Rivals,
    Settings,
}

/// How far each part was rolled when the panels were cleared, so that a press leaves it there.
#[derive(Resource, Default)]
pub struct Rolled(HashMap<Roll, ScrollPosition>);

pub fn clear(
    old: Query<Entity, With<Panel>>,
    rolls: Query<(&Roll, &ScrollPosition)>,
    mut rolled: ResMut<Rolled>,
    mut commands: Commands,
) {
    // Only what is there now: a page that was closed begins at its top.
    rolled.0 = rolls.iter().map(|(roll, place)| (*roll, place.clone())).collect();
    old.iter().for_each(|old| commands.entity(old).despawn());
}

/// The means to lay out a panel.
#[derive(bevy::ecs::system::SystemParam)]
pub struct Kit<'w, 's> {
    pub commands: Commands<'w, 's>,
    pub letters: Res<'w, Letters>,
    pub speech: Res<'w, Speech>,
    icons: Res<'w, Icons>,
    flags: Res<'w, Flags>,
    rolled: Res<'w, Rolled>,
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

/// Opens a page when a button is pressed.
pub fn open(page: Page) -> impl Fn(On<Activate>, ResMut<Page>) + Send + Sync + 'static {
    move |_, mut now| *now = page
}

impl Kit<'_, '_> {
    /// A new panel. The node says where it is.
    pub fn panel(&mut self, node: Node) -> Entity {
        let node = Node { padding: UiRect::all(px(16)), ..node };
        self.commands.spawn((Panel, sheet(node))).id()
    }

    /// A page in the middle of the screen, over everything else, with a title.
    pub fn page(&mut self, title: Words, width: f32) -> Entity {
        let shade = BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5));
        let cover = (Panel, whole_screen(), shade, GlobalZIndex(10));
        let cover = self.commands.spawn(cover).id();
        let node = Node {
            padding: UiRect::all(px(26)),
            width: px(width),
            max_width: percent(96),
            max_height: percent(94),
            ..column(16.0)
        };
        let sheet = self.commands.spawn((sheet(node), ChildOf(cover))).id();
        self.say(sheet, (title, &[]), (Style::Title, Role::Ink));
        sheet
    }

    /// Room for more than fits on the screen: the wheel moves it.
    pub fn roll(&mut self, parent: Entity, roll: Roll, node: Node) -> Entity {
        let node = Node { overflow: Overflow::scroll_y(), min_height: px(0), ..node };
        let place = self.rolled.0.get(&roll).cloned().unwrap_or_default();
        self.commands.spawn((node, roll, ScrollArea, place, ChildOf(parent))).id()
    }

    /// A button that opens a page.
    pub fn go(&mut self, parent: Entity, words: Words, page: Page) {
        let words = self.speech.say(words);
        self.button(parent, (Role::Raised, words), open(page));
    }

    /// One thing to choose, with every way to choose it.
    pub fn options<T: Copy + PartialEq + Send + Sync + 'static>(
        &mut self,
        parent: Entity,
        (label, choices, now): (Words, &[(T, Words)], T),
        set: fn(&mut Settings, T),
    ) {
        let line = self.setting(parent, label);
        for (choice, words) in choices.iter().copied() {
            let role = if choice == now { Role::Accent } else { Role::Raised };
            let words = self.speech.say(words);
            let action = move |_: On<Activate>, mut prefs: ResMut<Prefs>| set(&mut prefs.0, choice);
            self.button(line, (role, words), action);
        }
    }

    /// A line with a name on the left and room for its choices.
    pub fn setting(&mut self, parent: Entity, label: Words) -> Entity {
        let line = self.group(parent, row(8.0));
        let name = self.group(line, Node { width: px(190), flex_shrink: 0.0, ..column(0.0) });
        self.say(name, (label, &[]), (Style::Strong, Role::Ink));
        line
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

    /// A button with the flag and the own name of a language.
    pub fn language<M: 'static>(
        &mut self,
        parent: Entity,
        (role, language): (Role, Language),
        action: impl IntoObserverSystem<Activate, M>,
    ) {
        let means = (&*self.letters, &*self.flags);
        let one = named(&mut self.commands, parent, means, (role, language));
        self.commands.entity(one).observe(action);
    }

    /// A button that cannot be pressed now.
    pub fn still(&mut self, parent: Entity, words: &str) {
        let node = Node { padding: UiRect::axes(px(11), px(5)), min_height: px(36), ..row(0.0) };
        let one = self.group(parent, node);
        self.text(one, words, (Style::Small, Role::Faint));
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

    /// A row of little steps, each one higher than the one before it. `change` makes what happens
    /// when one is pressed.
    pub fn bars<M: 'static, A: IntoObserverSystem<Activate, M>>(
        &mut self,
        line: Entity,
        (now, most): (u8, u8),
        change: impl Fn(u8) -> A,
    ) {
        self.button(line, (Role::Raised, "−"), change(now.saturating_sub(1)));
        let steps = self.group(line, Node { flex_wrap: FlexWrap::NoWrap, ..row(3.0) });
        for step in 1..=most {
            let one = button(&mut self.commands, steps, Role::Paper);
            let align_items = AlignItems::FlexEnd;
            let node = Node { width: px(17), height: px(32), align_items, ..default() };
            self.commands.entity(one).insert(node).observe(change(step));
            let role = if step <= now { Role::Accent } else { Role::Raised };
            let bar = Node {
                width: percent(100),
                height: px(8.0 + f32::from(step) * 2.2),
                border_radius: BorderRadius::all(px(3)),
                ..default()
            };
            let look = (bar, Fill(role), BackgroundColor(Color::NONE), Pickable::IGNORE);
            self.commands.spawn((look, ChildOf(one)));
        }
        self.button(line, (Role::Raised, "+"), change((now + 1).min(most)));
    }

    pub fn icon(&mut self, parent: Entity, icon: Icon, size: f32) {
        let node = Node { width: px(size), height: px(size), flex_shrink: 0.0, ..default() };
        let picture = ImageNode::new(self.icons.of(icon));
        self.commands.spawn((picture, node, Pickable::IGNORE, ChildOf(parent)));
    }

    /// A number with the picture of what it counts.
    pub fn amount(&mut self, parent: Entity, icon: Icon, (value, look): (&str, (Style, Role))) {
        let one = self.group(parent, Node { flex_wrap: FlexWrap::NoWrap, ..row(4.0) });
        self.icon(one, icon, 22.0);
        self.text(one, value, look);
    }

    /// A line with a name, and food and gold below each other in every line.
    pub fn goods_line(
        &mut self,
        table: Entity,
        (words, look): (Words, (Style, Role)),
        (food, gold): (String, String),
    ) {
        let line = self.group(table, Node { flex_wrap: FlexWrap::NoWrap, ..row(4.0) });
        let name = self.group(line, Node { flex_grow: 1.0, ..column(0.0) });
        self.say(name, (words, &[]), look);
        for (icon, value) in [(Icon::Food, food), (Icon::Gold, gold)] {
            let place = self.group(line, Node { width: px(68), ..row(4.0) });
            if !value.is_empty() {
                self.amount(place, icon, (&value, look));
            }
        }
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
