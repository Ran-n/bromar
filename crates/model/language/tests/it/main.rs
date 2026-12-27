/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.843792
+ Revised: 	2026/12/27 21:30:47.843792
*/

//! Checks the texts.

use bromar_language::{Language, Text, region};
use bromar_world::REGIONS;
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
    for language in Language::ALL {
        let names: HashSet<_> = REGIONS.iter().map(|one| region(language, one.key)).collect();
        assert_eq!(names.len(), REGIONS.len());
        assert!(REGIONS.iter().all(|one| region(language, one.key) != one.key), "one has no name");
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
