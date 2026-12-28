/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 10:37:44.375895
+ Revised: 	2026/12/28 12:11:17.922522
*/

//! Days of the calendar.

use crate::Language;

const ENGLISH: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const GALICIAN: [&str; 12] = [
    "xaneiro", "febreiro", "marzo", "abril", "maio", "xuño", "xullo", "agosto", "setembro",
    "outubro", "novembro", "decembro",
];

/// A day in words. Months count from 1.
#[must_use]
pub fn date(language: Language, (year, month, day): (i16, i8, i8)) -> String {
    let month = usize::try_from(month - 1).unwrap_or_default().min(11);
    match language {
        Language::English => format!("{day} {} {year}", ENGLISH[month]),
        Language::Galician => format!("{day} de {} de {year}", GALICIAN[month]),
    }
}
