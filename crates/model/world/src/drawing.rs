/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 16:49:28.194235
+ Revised: 	2026/12/28 16:49:28.194235
*/

//! Maps as files: the width and height, then runs of equal dots.

use crate::World;

/// A picture whose dots say which region they belong to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Drawing {
    pub width: usize,
    pub height: usize,
    /// Row by row, with [`SEA`](crate::SEA) where there is no land.
    pub dots: Vec<u8>,
}

impl Drawing {
    /// Dots of a fine map in one dot of an [`Atlas`](crate::Atlas), each way.
    pub const FINER: usize = 2;

    /// The same map as the atlas of a world with more dots. It is only there to be looked at.
    #[must_use]
    pub fn fine(world: World) -> Self {
        Self::from_bytes(match world {
            World::Few => include_bytes!("../../../../assets/map/few-fine.bin"),
            World::More => include_bytes!("../../../../assets/map/more-fine.bin"),
            World::Many => include_bytes!("../../../../assets/map/many-fine.bin"),
        })
    }

    pub(crate) fn from_bytes(bytes: &[u8]) -> Self {
        let number = |at: usize| usize::from(u16::from_le_bytes([bytes[at], bytes[at + 1]]));
        let (width, height) = (number(0), number(2));
        let mut dots = Vec::with_capacity(width * height);
        for run in bytes[4..].as_chunks::<3>().0 {
            let long = usize::from(u16::from_le_bytes([run[1], run[2]]));
            dots.extend(std::iter::repeat_n(run[0], long));
        }
        assert_eq!(dots.len(), width * height, "the map file is whole");
        Self { width, height, dots }
    }

    /// The map as the bytes of its file.
    #[must_use]
    pub fn to_bytes(&self) -> Vec<u8> {
        to_bytes((self.width, self.height), &self.dots)
    }
}

pub(crate) fn to_bytes((width, height): (usize, usize), dots: &[u8]) -> Vec<u8> {
    let size = [width, height].map(|side| u16::try_from(side).unwrap_or(u16::MAX));
    let mut bytes: Vec<u8> = size.into_iter().flat_map(u16::to_le_bytes).collect();
    let runs = dots.chunk_by(|a, b| a == b);
    for part in runs.flat_map(|run| run.chunks(usize::from(u16::MAX))) {
        bytes.push(part[0]);
        bytes.extend(u16::try_from(part.len()).unwrap_or(u16::MAX).to_le_bytes());
    }
    bytes
}
