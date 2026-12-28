/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:47.603679
+ Revised: 	2026/12/28 12:11:17.952277
*/

//! Every text of the game, in every language.
//!
//! Each [`Text`] is written once, with all its translations beside it, so none can be missing.

mod dates;
mod names;
mod texts;

pub use dates::date;
pub use names::{player, region};
pub use texts::Text;

/// A language the game speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    Galician,
    English,
}

impl Language {
    /// Every language, in the order they are listed.
    pub const ALL: [Self; 2] = [Self::Galician, Self::English];

    /// Its name in itself.
    #[must_use]
    pub const fn own_name(self) -> &'static str {
        match self {
            Self::Galician => "Galego",
            Self::English => "English",
        }
    }

    /// The short code it is saved as.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Galician => "gl",
            Self::English => "en",
        }
    }

    /// The language for a system setting such as `gl-ES`. Anything unknown is English.
    #[must_use]
    pub fn from_code(code: &str) -> Self {
        if code.to_ascii_lowercase().starts_with("gl") { Self::Galician } else { Self::English }
    }

    /// A text in this language.
    #[must_use]
    pub const fn say(self, text: Text) -> &'static str {
        text.in_language(self)
    }

    /// A text in this language, with values in its `{}` parts, in order.
    #[must_use]
    pub fn say_with(self, text: Text, values: &[&dyn std::fmt::Display]) -> String {
        let mut values = values.iter();
        let mut parts = self.say(text).split("{}");
        let mut filled = parts.next().unwrap_or_default().to_owned();
        for part in parts {
            if let Some(value) = values.next() {
                filled.push_str(&value.to_string());
            }
            filled.push_str(part);
        }
        filled
    }
}
