/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 00:59:36.927850
+ Revised: 	2026/12/28 00:59:36.927850
*/

//! The world in some 80 regions: those of the finest division, put together.

use crate::many::{PARTS, REGIONS as PIECES, SEA_LANES as PIECE_LANES};
use crate::{Region, many};
use std::sync::LazyLock;

/// Most food or gold that one of these regions gives.
const RICHEST: u32 = 6;

/// Each is as rough as its first part and gives what all of them give, up to a point.
pub static REGIONS: LazyLock<Vec<Region>> = LazyLock::new(|| {
    let mut regions: Vec<Region> = Vec::new();
    for (piece, whole) in PIECES.iter().zip(PARTS) {
        if let Some(region) = regions.iter_mut().find(|region| region.key == *whole) {
            region.food = (region.food + piece.food).min(RICHEST);
            region.gold = (region.gold + piece.gold).min(RICHEST);
            region.around.to_mut().extend_from_slice(&piece.around);
        } else {
            regions.push(Region { key: whole, ..piece.clone() });
        }
    }
    regions
});

pub static SEA_LANES: LazyLock<Vec<(&str, &str)>> = LazyLock::new(|| {
    let whole = |key: &str| PIECES.iter().position(|piece| piece.key == key).map(|at| PARTS[at]);
    let mut lanes: Vec<_> = PIECE_LANES
        .iter()
        .filter_map(|(one, other)| Some((whole(one)?, whole(other)?)))
        .filter(|(one, other)| one != other)
        .collect();
    lanes.sort_unstable();
    lanes.dedup();
    lanes
});

const _: () = assert!(many::REGIONS.len() == many::PARTS.len());
