/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.684271
+ Revised: 	2026/12/27 21:30:47.684271
*/

//! Names of regions and players.

use crate::Language;

/// Regions by the key they have in `bromar-world`: English, then Galician.
#[rustfmt::skip]
const REGIONS: [(&str, &str, &str); 41] = [
    ("alaska", "Alaska", "Alasca"),
    ("hudson", "Hudson Bay", "Baía de Hudson"),
    ("labrador", "Labrador", "Labrador"),
    ("greenland", "Greenland", "Groenlandia"),
    ("pacific-coast", "Pacific Coast", "Costa do Pacífico"),
    ("great-plains", "Great Plains", "Grandes Chairas"),
    ("appalachia", "Appalachia", "Apalaches"),
    ("mexico", "Mexico", "México"),
    ("caribbean", "Caribbean", "Caribe"),
    ("andes", "Andes", "Andes"),
    ("amazon", "Amazon", "Amazonia"),
    ("brazil", "Brazil", "Brasil"),
    ("pampas", "Pampas", "Pampa"),
    ("isles", "Northern Isles", "Illas do Norte"),
    ("iberia", "Iberia", "Iberia"),
    ("gaul", "Gaul", "Galia"),
    ("scandinavia", "Scandinavia", "Escandinavia"),
    ("italy", "Italy", "Italia"),
    ("danube", "Danube", "Danubio"),
    ("steppe", "Western Steppe", "Estepa Occidental"),
    ("maghreb", "Maghreb", "Magreb"),
    ("nile", "Nile", "Nilo"),
    ("guinea", "Guinea", "Guinea"),
    ("congo", "Congo", "Congo"),
    ("rift", "Great Rift", "Gran Rift"),
    ("cape", "The Cape", "O Cabo"),
    ("anatolia", "Anatolia", "Anatolia"),
    ("arabia", "Arabia", "Arabia"),
    ("persia", "Persia", "Persia"),
    ("turan", "Turan", "Turán"),
    ("siberia", "Siberia", "Siberia"),
    ("kamchatka", "Kamchatka", "Kamchatka"),
    ("mongolia", "Mongolia", "Mongolia"),
    ("china", "China", "China"),
    ("india", "India", "India"),
    ("indochina", "Indochina", "Indochina"),
    ("nippon", "Japan and Korea", "Xapón e Corea"),
    ("spice-islands", "Spice Islands", "Illas das Especias"),
    ("papua", "Papua", "Papúa"),
    ("outback", "Outback", "Deserto Australiano"),
    ("coral-coast", "Coral Coast", "Costa do Coral"),
];

/// The name of a region. A key without a name is shown as it is.
#[must_use]
pub fn region(language: Language, key: &'static str) -> &'static str {
    REGIONS.iter().find(|names| names.0 == key).map_or(key, |names| match language {
        Language::English => names.1,
        Language::Galician => names.2,
    })
}

/// The name of a player, by number. The first one is the person playing.
#[must_use]
pub fn player(language: Language, number: u8) -> &'static str {
    match (number, language) {
        (0, Language::English) => "You",
        (0, Language::Galician) => "Ti",
        (1, _) => "Torvak",
        (2, _) => "Selmira",
        (3, _) => "Quillon",
        (4, _) => "Ondara",
        _ => "Hesk",
    }
}
