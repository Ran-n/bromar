/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:45.570779
+ Revised: 	2026/12/29 11:17:42.202729
*/

//! Who made the program, which version it is and where to read more.

use crate::kit::{Kit, column, open, row};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use bromar_language::Text as Words;
use bromar_ui_shared::Page;
use bromar_ui_shared::theme::{Role, Style, Theme};
use std::path::PathBuf;

/// What the program knows about itself.
#[derive(Resource, Clone, Debug, Default)]
pub struct Facts {
    pub version: String,
    /// The folder for the text with the licences of others.
    pub folder: Option<PathBuf>,
}

const HOME: &str = "https://github.com/Ran-n/bromar";
/// Where the newest version can be downloaded.
pub const NEWEST: &str = "https://github.com/Ran-n/bromar/releases/latest";
pub const CHANGES: &str = "https://github.com/Ran-n/bromar/blob/main/CHANGELOG.md";
const COMPANY: &str = "https://breren.com";
const LICENCES: &str = include_str!("../../../../assets/third-party.txt");

/// The pictures of the page.
#[derive(Resource, Default)]
pub struct Marks {
    game: Handle<Image>,
    company: [Handle<Image>; 2],
}

pub fn lay_out(facts: Res<Facts>, (marks, theme): (Res<Marks>, Res<Theme>), mut kit: Kit) {
    let page = kit.page(Words::About, 640.0);
    let head = kit.group(page, Node { flex_wrap: FlexWrap::NoWrap, ..row(20.0) });
    picture(&mut kit, head, (marks.game.clone(), 96.0));
    let words = kit.group(head, column(4.0));
    kit.text(words, "Bromar", (Style::Title, Role::Ink));
    kit.say(words, (Words::AboutLine, &[]), (Style::Body, Role::Ink));
    kit.say(words, (Words::Version, &[&facts.version]), (Style::Small, Role::Faint));

    let maker = kit.group(page, Node { flex_wrap: FlexWrap::NoWrap, ..row(16.0) });
    picture(&mut kit, maker, (marks.company[usize::from(theme.dark)].clone(), 56.0));
    let words = kit.group(maker, column(4.0));
    kit.say(words, (Words::MadeBy, &[&"Ran# · Breren"]), (Style::Strong, Role::Ink));
    link(&mut kit, words, ("breren.com", COMPANY.to_owned()));

    kit.say(page, (Words::NameStory, &[]), (Style::Small, Role::Faint));
    let links = kit.group(page, row(8.0));
    for (words, path) in [
        (Words::Licence, "/blob/main/LICENSE"),
        (Words::Source, ""),
        (Words::Changes, "/blob/main/CHANGELOG.md"),
        (Words::Report, "/issues"),
    ] {
        let words = kit.speech.say(words);
        link(&mut kit, links, (words, format!("{HOME}{path}")));
    }
    let last = kit.group(page, row(8.0));
    let back = kit.speech.say(Words::Back);
    kit.button(last, (Role::Raised, back), open(Page::Settings));
    let words = kit.speech.say(Words::ThirdParty);
    kit.button(last, (Role::Raised, words), show_licences);
    kit.say(last, (Words::MapNote, &[]), (Style::Small, Role::Faint));
}

fn picture(kit: &mut Kit, parent: Entity, (picture, side): (Handle<Image>, f32)) {
    let node = Node { height: px(side), width: px(side), flex_shrink: 0.0, ..default() };
    kit.commands.spawn((ImageNode::new(picture), node, ChildOf(parent)));
}

/// A button that opens a page in the browser.
pub fn link(kit: &mut Kit, parent: Entity, (words, address): (&str, String)) {
    let action = move |_: On<Activate>| {
        if let Err(error) = open::that_detached(&address) {
            warn!("the browser did not open: {error}");
        }
    };
    kit.button(parent, (Role::Raised, words), action);
}

/// Writes the licences of others to a file and opens it in the person's text editor.
fn show_licences(_: On<Activate>, facts: Res<Facts>) {
    let Some(folder) = &facts.folder else { return };
    let file = folder.join("third-party.txt");
    let done = std::fs::create_dir_all(folder)
        .and_then(|()| std::fs::write(&file, LICENCES))
        .and_then(|()| open::that_detached(&file));
    if let Err(error) = done {
        warn!("the licences did not open: {error}");
    }
}

pub fn load_marks(mut images: ResMut<Assets<Image>>, mut commands: Commands) {
    let mut load = |bytes: &[u8]| {
        use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
        let kind = ImageType::Extension("png");
        let formats = CompressedImageFormats::NONE;
        let read =
            Image::from_buffer(bytes, kind, formats, true, ImageSampler::linear(), default());
        read.map(|image| images.add(image)).unwrap_or_default()
    };
    commands.insert_resource(Marks {
        game: load(include_bytes!("../../../../assets/brand/bromar-256.png")),
        company: [
            load(include_bytes!("../../../../assets/brand/breren-logo-light.png")),
            load(include_bytes!("../../../../assets/brand/breren-logo-dark.png")),
        ],
    });
}
