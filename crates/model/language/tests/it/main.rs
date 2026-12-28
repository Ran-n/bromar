/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.843792
+ Revised: 	2026/12/28 02:02:25.023546
*/

//! Checks the texts.

use bromar_language::{Language, Text, region};
use bromar_world::World;
use std::collections::HashSet;

#[test]
fn every_text_takes_the_same_values_in_every_language() {
    let holes = |language: Language, text| language.say(text).matches("{}").count();
    for text in Text::ALL {
        let expected = holes(Language::English, *text);
        assert!(!Language::Galician.say(*text).is_empty());
        assert_eq!(holes(Language::Galician, *text), expected, "{text:?}");
    }
}

#[test]
fn every_region_has_its_own_name() {
    for (language, world) in Language::ALL.into_iter().flat_map(|one| World::ALL.map(|w| (one, w)))
    {
        let names: HashSet<_> = world.list().iter().map(|one| region(language, one.key)).collect();
        assert_eq!(names.len(), world.list().len());
        let named = |one: &bromar_world::Region| region(language, one.key) != one.key;
        assert!(world.list().iter().all(named), "one has no name");
    }
}

#[test]
fn values_go_in_order() {
    let said = Language::English.say_with(Text::NewsYouTook, &[&"Gaul", &3]);
    assert_eq!(said, "Gaul: yours, with 3 left");
}

#[test]
fn unknown_systems_speak_english() {
    assert_eq!(Language::from_code("gl-ES"), Language::Galician);
    assert_eq!(Language::from_code("fr-FR"), Language::English);
    Language::ALL.iter().for_each(|one| assert_eq!(Language::from_code(one.code()), *one));
}
