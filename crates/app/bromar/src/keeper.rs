/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:58:59.684258
+ Revised: 	2026/12/29 11:17:38.513318
*/

//! Keeps the game and the person's choices on the disk, and brings them back.
//!
//! The game is saved by itself a moment after every change, when it is put away and when the
//! program closes, however that happens.

use bevy::app::AppExit;
use bevy::prelude::*;
use bromar_language::Language;
use bromar_save::{Unreadable, read, summary, write};
use bromar_storage::{GameId, Keeper, Settings, Storage, system_language};
use bromar_ui_shared::shelf::{Ask, Kept, Shelf, Trouble};
use bromar_ui_shared::{Choice, Desk, Page, Permit, Prefs, Speech, Stage};
use bromar_updater::report_newer_data;
use std::collections::HashMap;
use std::time::SystemTime;

/// Seconds without a change before the game is written.
const PAUSE: f32 = 0.6;
/// Seconds until something that the disk refused is written again.
const PATIENCE: f32 = 5.0;

/// The disk, and the game on the table as it is there.
#[derive(Resource, Default)]
pub struct Disk {
    storage: Option<Storage>,
    keeper: Option<Keeper>,
    /// The number of the game on the table, once it was saved.
    game: Option<GameId>,
    written: String,
    /// Every game saved since the start, as it should be on the disk. The disk may refuse one after
    /// the person left it.
    texts: HashMap<GameId, String>,
    /// The choices as they are on the disk.
    remembered: Option<Settings>,
    /// Seconds until the game is written, when something changed.
    due: Option<f32>,
    /// Seconds until what was refused is written again.
    again: Option<f32>,
    /// Whether the person knows already that nothing can be saved.
    told: bool,
}

/// Reads the choices and the list of games before anything is shown.
pub fn open(app: &mut App, storage: Option<Storage>) {
    let mut settings = storage.as_ref().map(Storage::settings).unwrap_or_default();
    // As on the disk, so that a language taken from the installer is written there.
    let remembered = Some(settings.clone());
    if let Some(storage) = &storage {
        storage.follow_installer(&mut settings);
    }
    let language = settings.language.clone().unwrap_or_else(system_language);
    app.insert_resource(Speech(Language::from_code(&language)));
    if let Some(setup) = settings.setup.filter(|setup| (1..=5).contains(&setup.rivals)) {
        app.insert_resource(Choice(setup));
    }
    app.insert_resource(Prefs(settings));
    let kept = storage.as_ref().map(list).unwrap_or_default();
    if kept.iter().any(|kept| matches!(kept.summary, Err(Unreadable::TooNew(_)))) {
        report_newer_data();
    }
    app.insert_resource(Shelf(kept));
    let keeper = storage.clone().and_then(|storage| match Keeper::new(storage) {
        Ok(keeper) => Some(keeper),
        Err(error) => {
            error!("nothing can be saved: {error}");
            None
        }
    });
    app.insert_resource(Disk { storage, keeper, remembered, ..Disk::default() });
    app.add_systems(OnEnter(Stage::Start), |mut disk: ResMut<Disk>| {
        disk.game = None;
        disk.written.clear();
        disk.due = None;
    });
    app.add_systems(Update, (answer, note_choices, note_game, complain));
}

fn list(storage: &Storage) -> Vec<Kept> {
    let games = storage.games().into_iter();
    let read = |id| storage.game(id).map_err(|error| Unreadable::Damaged(error.to_string()));
    games
        .map(|(id, saved)| Kept { id, saved, summary: read(id).and_then(|t| summary(&t)) })
        .collect()
}

/// Does what the screen asks for.
fn answer(
    mut asked: MessageReader<Ask>,
    (mut disk, mut shelf): (ResMut<Disk>, ResMut<Shelf>),
    desk: Option<Res<Desk>>,
    (mut next, mut exit, mut commands): (
        ResMut<NextState<Stage>>,
        MessageWriter<AppExit>,
        Commands,
    ),
) {
    for ask in asked.read() {
        match *ask {
            Ask::Open(id) => {
                let on_disk = || disk.storage.as_ref().and_then(|storage| storage.game(id).ok());
                let game = disk.texts.get(&id).cloned().or_else(on_disk);
                commands.run_system_cached_with(lay_out, (id, game.unwrap_or_default()));
            }
            Ask::Forget(id) => {
                shelf.0.retain(|kept| kept.id != id);
                disk.texts.remove(&id);
                if let Some(keeper) = &disk.keeper {
                    keeper.forget(id);
                }
            }
            Ask::Leave => {
                if let Some(desk) = &desk {
                    disk.save(desk, &mut shelf);
                }
                next.set(Stage::Start);
            }
            Ask::Quit => {
                exit.write(AppExit::Success);
            }
        }
    }
}

/// Goes on with a saved game, if the game may be played.
fn lay_out(
    In((id, text)): In<(GameId, String)>,
    (mut disk, permit): (ResMut<Disk>, Res<Permit>),
    (mut trouble, mut page, mut next): (ResMut<Trouble>, ResMut<Page>, ResMut<NextState<Stage>>),
    mut commands: Commands,
) {
    if !permit.may_play() {
        return;
    }
    match read(&text) {
        Ok(saved) => {
            let desk = Desk::lay_out(saved);
            next.set(if desk.is_over() { Stage::Over } else { Stage::Orders });
            commands.insert_resource(desk);
            *page = Page::Table;
            disk.game = Some(id);
            disk.written = text;
        }
        Err(error) => {
            warn!("game {} did not open: {error}", id.0);
            let newer = matches!(error, Unreadable::TooNew(_));
            *trouble = if newer { Trouble::TooNew } else { Trouble::NotRead };
        }
    }
}

/// Remembers a choice as soon as it is made.
fn note_choices(
    (speech, choice): (Res<Speech>, Res<Choice>),
    desk: Option<Res<Desk>>,
    (mut prefs, mut disk): (ResMut<Prefs>, ResMut<Disk>),
) {
    if speech.is_changed() && !speech.is_added() {
        prefs.0.language = Some(speech.0.code().to_owned());
    }
    if choice.is_changed() && !choice.is_added() {
        prefs.0.setup = Some(choice.0);
    }
    let habit = desk.filter(|desk| desk.is_changed()).map(|desk| desk.plan().habit());
    if habit.is_some() && prefs.0.plan != habit {
        prefs.0.plan = habit;
    }
    if disk.remembered.as_ref() != Some(&prefs.0) && disk.again.is_none() {
        disk.remembered = Some(prefs.0.clone());
        if let Some(keeper) = &disk.keeper {
            keeper.remember(&prefs.0);
        }
    }
}

fn note_game(
    time: Res<Time>,
    desk: Option<Res<Desk>>,
    stage: Res<State<Stage>>,
    (mut disk, mut shelf): (ResMut<Disk>, ResMut<Shelf>),
) {
    let Some(desk) = desk.filter(|_| *stage.get() != Stage::Start) else { return };
    if desk.is_changed() {
        disk.due = Some(PAUSE);
        disk.told = false;
    }
    let Some(due) = disk.due else { return };
    disk.due = Some(due - time.delta_secs());
    if due <= time.delta_secs() {
        disk.save(&desk, &mut shelf);
    }
}

impl Disk {
    /// Takes nothing on the disk for granted, so that everything is written again: at once the
    /// games that were left, and the one on the table with its next save.
    fn write_again(&mut self) {
        self.again = None;
        self.written.clear();
        self.remembered = None;
        let left = self.texts.iter().filter(|(id, _)| Some(**id) != self.game);
        for (id, text) in left {
            if let Some(keeper) = &self.keeper {
                keeper.keep(*id, text.clone());
            }
        }
    }

    /// Hands the game to the keeper if it is not what was written last.
    fn save(&mut self, desk: &Desk, shelf: &mut Shelf) {
        self.due = None;
        let Some(keeper) = &self.keeper else { return };
        let text = match write(&desk.table, &desk.draft, &desk.news) {
            Ok(text) => text,
            Err(error) => {
                error!("the game cannot be written down: {error}");
                return;
            }
        };
        if text == self.written {
            return;
        }
        let listed = shelf.0.iter().map(|kept| kept.id.0 + 1).max().unwrap_or(1);
        let fresh = self.storage.as_ref().map_or(1, |storage| storage.fresh().0);
        let id = *self.game.get_or_insert(GameId(fresh.max(listed)));
        let kept = Kept { id, saved: SystemTime::now(), summary: summary(&text) };
        shelf.0.retain(|kept| kept.id != id);
        shelf.0.insert(0, kept);
        keeper.keep(id, text.clone());
        self.texts.insert(id, text.clone());
        self.written = text;
    }
}

/// Tells the person when the disk refused something, and tries again after a while.
fn complain(time: Res<Time>, mut disk: ResMut<Disk>, mut trouble: ResMut<Trouble>) {
    if let Some(error) = disk.keeper.as_ref().and_then(Keeper::failure) {
        error!("the disk refused: {error}");
        disk.again = Some(PATIENCE);
        if !std::mem::replace(&mut disk.told, true) {
            *trouble = Trouble::NotSaved;
        }
    }
    let Some(again) = disk.again else { return };
    disk.again = Some(again - time.delta_secs());
    if again <= 0.0 {
        disk.write_again();
        disk.due = Some(0.0);
    }
}

/// Saves the game and waits until everything is on the disk.
pub fn close(
    desk: Option<Res<Desk>>,
    stage: Res<State<Stage>>,
    prefs: Res<Prefs>,
    (mut disk, mut shelf): (ResMut<Disk>, ResMut<Shelf>),
) {
    if disk.again.is_some() {
        disk.write_again();
    }
    if let Some(desk) = desk.filter(|_| *stage.get() != Stage::Start) {
        disk.save(&desk, &mut shelf);
    }
    let Some(keeper) = disk.keeper.take() else { return };
    if disk.remembered.as_ref() != Some(&prefs.0) {
        keeper.remember(&prefs.0);
    }
    for error in keeper.finish() {
        error!("the disk refused at the end: {error}");
    }
}
