/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.864003
+ Revised: 	2026/12/28 18:44:24.919733
*/

//! The field for the key. It takes any way of writing one, keeps capitals only, and what was typed
//! outlives the page, which is laid out anew at every change.

use crate::kit::Kit;
use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::{EditableText, TextCursorStyle, TextEdit, TextEditChange, TextReadWriteMode};
use bevy::ui::InteractionDisabled;
use bevy::ui_widgets::TextInput;
use bromar_ui_shared::Permit;
use bromar_ui_shared::theme::{Fill, Role, Theme, Written};

const HINT: &str = "BRN-XXXX-XXXX-XXXX-XXXX";
const LONGEST: usize = 40;
const SIZE: f32 = 19.0;

/// The key as far as it is typed. It is never printed.
#[derive(Resource, Default)]
pub struct Typed(pub String);

/// How a key looks, shown until there is something in the field.
#[derive(Component)]
pub(super) struct Hint;

pub fn lay_out(kit: &mut Kit, card: Entity, (typed, theme, busy): (&Typed, &Theme, bool)) {
    let node = Node {
        width: percent(100),
        padding: UiRect::axes(px(12), px(11)),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::all(px(9)),
        ..default()
    };
    let rim = BorderColor::all(if busy { theme.raised } else { theme.accent });
    let back = Fill(if busy { Role::Paper } else { Role::Raised });
    let look = (node, rim, back, BackgroundColor(Color::NONE), ChildOf(card));
    let frame = kit.commands.spawn(look).id();
    let letters = kit.letters.even_of(SIZE);
    let node =
        Node { position_type: PositionType::Absolute, left: px(12), top: px(11), ..default() };
    let seen = shown(&typed.0);
    let hint = (Hint, Text::new(HINT), letters.clone(), Written(Role::Faint), node, seen);
    kit.commands.spawn((hint, Pickable::IGNORE, ChildOf(frame)));

    let mut text = EditableText::new(&typed.0);
    text.cursor_width = 0.12;
    let cursor = TextCursorStyle {
        color: theme.ink,
        selection_color: theme.accent.with_alpha(0.35),
        unfocused_selection_color: Color::NONE,
        ..default()
    };
    let ink = Written(if busy { Role::Faint } else { Role::Ink });
    let node = Node { width: percent(100), ..default() };
    let input = (TextInput, text, TextLayout::no_wrap(), letters, ink, cursor, node);
    let mut input = kit.commands.spawn((input, ChildOf(frame)));
    input.observe(tidy);
    if busy {
        input.insert((InteractionDisabled, TextReadWriteMode::Static));
    }
}

type Open = (With<TextInput>, Without<InteractionDisabled>);

/// The only field on the page always has the keys, also after a click beside it.
pub fn keep_focus(fields: Query<Entity, Open>, mut focus: ResMut<InputFocus>) {
    if let Some(field) = fields.iter().next().filter(|field| focus.get() != Some(*field)) {
        focus.set(field, FocusCause::Navigated);
    }
}

fn shown(typed: &str) -> Visibility {
    if typed.is_empty() { Visibility::Inherited } else { Visibility::Hidden }
}

/// What a key can hold, in capitals.
fn clean(text: &str) -> String {
    let fits = |letter: &char| letter.is_ascii_alphanumeric() || matches!(letter, '-' | ' ');
    text.chars().filter(fits).take(LONGEST).collect::<String>().to_ascii_uppercase()
}

/// Remembers what is typed and takes out what no key has, with the cursor where it was.
fn tidy(
    change: On<TextEditChange>,
    mut fields: Query<&mut EditableText>,
    mut hints: Query<&mut Visibility, With<Hint>>,
    mut typed: ResMut<Typed>,
) {
    let Ok(mut field) = fields.get_mut(change.event_target()) else { return };
    let now = field.value().to_string();
    let tidied = clean(&now);
    if tidied != now {
        let cursor = field.editor().raw_selection().focus().index();
        let before = clean(now.get(..cursor).unwrap_or(&now)).len();
        field.editor_mut().set_text(&tidied);
        field.queue_edit(TextEdit::TextStart(false));
        (0..before).for_each(|_| field.queue_edit(TextEdit::Right(false)));
    }
    for mut hint in &mut hints {
        hint.set_if_neq(shown(&tidied));
    }
    typed.0 = tidied;
}

/// A key that did its work is not kept.
pub fn forget(permit: Res<Permit>, mut typed: ResMut<Typed>) {
    if permit.status.is_licensed() {
        typed.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn a_pasted_key_loses_what_is_not_part_of_it() {
        assert_eq!(clean("\tbrn-79yn-44xq\r\n"), "BRN-79YN-44XQ");
        assert_eq!(clean(&"a".repeat(99)).len(), super::LONGEST);
    }
}
