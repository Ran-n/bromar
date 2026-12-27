/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.337909
+ Revised: 	2026/12/27 21:30:49.337909
*/

//! Gives scraps of land to the region around them.

use bromar_world::SEA;
use std::cmp::Reverse;
use std::collections::BTreeMap;

/// Connected land of one region.
struct Piece {
    region: u8,
    dots: Vec<usize>,
    /// Length of the border with each other region.
    borders: BTreeMap<u8, usize>,
}

/// A region keeps its largest piece and its islands. Any other piece that touches another region
/// by land goes to the one it touches most, so that no region has a corner across a strait.
pub fn join_scraps(mut dots: Vec<u8>, width: usize) -> Vec<u8> {
    let mut pieces = pieces(&dots, width);
    pieces.sort_by_key(|piece| (piece.region, Reverse(piece.dots.len())));
    let mut kept = None;
    for piece in &pieces {
        let largest = kept != Some(piece.region);
        kept = Some(piece.region);
        let host = piece.borders.iter().max_by_key(|(_, long)| **long).map(|(region, _)| *region);
        if let Some(host) = host.filter(|_| !largest) {
            piece.dots.iter().for_each(|at| dots[*at] = host);
        }
    }
    dots
}

fn pieces(dots: &[u8], width: usize) -> Vec<Piece> {
    let mut seen = vec![false; dots.len()];
    let mut pieces = Vec::new();
    for start in 0..dots.len() {
        if dots[start] != SEA && !seen[start] {
            pieces.push(grow(dots, width, (start, &mut seen)));
        }
    }
    pieces
}

/// Follows land of the same region from a dot to its ends.
fn grow(dots: &[u8], width: usize, (start, seen): (usize, &mut [bool])) -> Piece {
    let region = dots[start];
    let mut piece = Piece { region, dots: vec![start], borders: BTreeMap::new() };
    seen[start] = true;
    let mut next = 0;
    while let Some(at) = piece.dots.get(next).copied() {
        next += 1;
        let around = [at.checked_sub(1), Some(at + 1), at.checked_sub(width), Some(at + width)];
        for near in around.into_iter().flatten().filter(|near| *near < dots.len()) {
            if dots[near] == region && !seen[near] {
                seen[near] = true;
                piece.dots.push(near);
            } else if dots[near] != region && dots[near] != SEA {
                *piece.borders.entry(dots[near]).or_default() += 1;
            }
        }
    }
    piece
}
