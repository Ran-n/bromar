/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:51.942916
+ Revised: 	2026/12/29 11:17:43.881104
*/

//! The flag that opens the list of languages.

use crate::Speech;
use crate::button::button;
use crate::flags::Flags;
use crate::theme::{Fill, Letters, Role, Style, sheet};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Language;

const FLAG: Vec2 = Vec2::new(36.0, 24.0);

/// The list that opens under a flag.
#[derive(Component)]
pub struct LanguageList;

/// Shows the flag of the language in use.
#[derive(Component)]
struct FlagInUse;

/// The mark beside the language in use.
#[derive(Component)]
struct Tick(Language);

pub fn build(app: &mut App) {
    app.add_systems(Update, show_language);
}

fn flag(commands: &mut Commands, parent: Entity, picture: Handle<Image>) -> Entity {
    let node = Node { width: px(FLAG.x), height: px(FLAG.y), ..default() };
    let rim = Outline::new(px(1), Val::ZERO, Color::srgba(0.0, 0.0, 0.0, 0.35));
    commands.spawn((ImageNode::new(picture), node, rim, ChildOf(parent))).id()
}

/// Lays out the flag button and its list, which stays closed until it is asked for.
pub fn lay_out(commands: &mut Commands, parent: Entity, (letters, flags): (&Letters, &Flags)) {
    let open = button(commands, parent, Role::Raised);
    let picture = flag(commands, open, Handle::default());
    commands.entity(picture).insert(FlagInUse);
    let node = Node {
        display: Display::None,
        flex_direction: FlexDirection::Column,
        row_gap: px(6),
        padding: UiRect::all(px(8)),
        ..default()
    };
    let list = commands.spawn((LanguageList, sheet(node), ChildOf(parent))).id();
    commands.entity(open).observe(move |_: On<Activate>, mut nodes: Query<&mut Node>| {
        if let Ok(mut list) = nodes.get_mut(list) {
            list.display =
                if list.display == Display::None { Display::Flex } else { Display::None };
        }
    });
    for language in Language::ALL {
        one(commands, list, (letters, flags), language);
    }
}

/// A button with the flag of a language and its own name.
pub fn named(
    commands: &mut Commands,
    parent: Entity,
    (letters, flags): (&Letters, &Flags),
    (role, language): (Role, Language),
) -> Entity {
    let one = button(commands, parent, role);
    flag(commands, one, flags.of(language));
    let ink = if role == Role::Accent { Role::AccentInk } else { Role::Ink };
    let words = letters.style(Style::Body, ink);
    commands.spawn((Text::new(language.own_name()), words, ChildOf(one)));
    one
}

fn one(
    commands: &mut Commands,
    list: Entity,
    (letters, flags): (&Letters, &Flags),
    language: Language,
) {
    let one = named(commands, list, (letters, flags), (Role::Raised, language));
    let mark = Node { width: px(9), height: px(9), border_radius: BorderRadius::MAX, ..default() };
    let mark = (Tick(language), mark, Fill(Role::Accent), BackgroundColor(Color::NONE));
    commands.spawn((mark, ChildOf(one)));
    commands.entity(one).observe(
        move |_: On<Activate>, mut speech: ResMut<Speech>, mut nodes: Query<&mut Node>| {
            speech.set_if_neq(Speech(language));
            if let Ok(mut list) = nodes.get_mut(list) {
                list.display = Display::None;
            }
        },
    );
}

type Fresh = Or<(Added<FlagInUse>, Added<Tick>)>;

fn show_language(
    shown: (Res<Speech>, Res<Flags>),
    fresh: Query<(), Fresh>,
    mut pictures: Query<&mut ImageNode, With<FlagInUse>>,
    mut ticks: Query<(&Tick, &mut Visibility)>,
) {
    let (speech, flags) = shown;
    if !speech.is_changed() && fresh.is_empty() {
        return;
    }
    for mut picture in &mut pictures {
        picture.image = flags.of(speech.0);
    }
    for (tick, mut sight) in &mut ticks {
        *sight = if tick.0 == speech.0 { Visibility::Inherited } else { Visibility::Hidden };
    }
}
