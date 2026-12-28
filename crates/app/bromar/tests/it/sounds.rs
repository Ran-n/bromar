/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:03.192915
+ Revised: 	2026/12/28 00:59:03.192915
*/

//! What would be heard. Nothing here reaches the loudspeakers.

use crate::{begin, place, press, start, until};
use bevy::prelude::*;
use bromar_sound::Effect;
use bromar_storage::Storage;
use bromar_ui_shared::{Desk, Prefs, Stage};
use bromar_ui_sound::Heard;

#[derive(Resource, Default)]
struct Ear(Vec<Effect>);

#[test]
fn orders_marches_and_fights_are_heard() {
    let folder = tempfile::tempdir().expect("a folder");
    let mut app = start(Storage::at(folder.path()));
    app.init_resource::<Ear>();
    app.add_systems(Last, |mut heard: MessageReader<Heard>, mut ear: ResMut<Ear>| {
        ear.0.extend(heard.read().map(|heard| heard.0));
    });
    app.world_mut().resource_mut::<Prefs>().0.hurry = true;
    begin(&mut app);
    let heard = |app: &mut App| {
        app.update();
        app.update();
        std::mem::take(&mut app.world_mut().resource_mut::<Ear>().0)
    };
    heard(&mut app);
    app.world_mut().resource_mut::<Desk>().recruit((place("iberia"), bromar_rules::Kind::Foot), 1);
    assert_eq!(heard(&mut app), [Effect::Recruit]);
    app.world_mut().resource_mut::<Desk>().click(place("gaul"));
    assert_eq!(heard(&mut app), [Effect::Order]);
    press(&mut app, KeyCode::Enter);
    until(&mut app, Stage::March);
    assert!(heard(&mut app).contains(&Effect::March));
    until(&mut app, Stage::Orders);
    assert!(heard(&mut app).contains(&Effect::Taken));
}
