/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/28 01:01:41.846659
+ Revised: 	2026/12/28 01:01:41.846659
*/

//! The three ways to colour the map, each light and dark.

use crate::ground::{Coat, Dot, Edge, Outline, Rgb, noise};
use bromar_storage::Look;

/// How the map is painted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brush {
    pub look: Look,
    pub dark: bool,
}

impl Brush {
    /// The colour of water far from any land.
    pub const fn open_sea(self) -> Rgb {
        match (self.look, self.dark) {
            (Look::Painted, false) => [66.0, 106.0, 124.0],
            (Look::Painted, true) => [55.0, 89.0, 104.0],
            (Look::OldAtlas, false) => [228.0, 211.0, 172.0],
            (Look::OldAtlas, true) => [104.0, 90.0, 66.0],
            (Look::WarRoom, false) => [203.0, 215.0, 224.0],
            (Look::WarRoom, true) => [16.0, 24.0, 34.0],
        }
    }

    pub fn water(self, dot: &Dot) -> Rgb {
        match self.look {
            Look::Painted => self.painted_water(dot),
            Look::OldAtlas => self.inked_water(dot),
            Look::WarRoom => self.charted_water(dot),
        }
    }

    pub fn land(self, dot: &Dot, coat: &Coat, edge: Edge) -> Rgb {
        let ground = match self.look {
            Look::Painted => self.painted_land(dot, coat),
            Look::OldAtlas => self.inked_land(dot, coat),
            Look::WarRoom => self.charted_land(dot, coat),
        };
        match (edge, coat.outline) {
            (Edge::None, _) => ground,
            (_, Outline::Chosen) => self.chosen(),
            (_, Outline::InReach) => mix(ground, self.chosen(), 0.55),
            _ => self.line(dot, ground, (edge, coat.dark)),
        }
    }

    /// The line around the chosen region.
    const fn chosen(self) -> Rgb {
        match (self.look, self.dark) {
            (Look::OldAtlas, false) => [150.0, 28.0, 18.0],
            (Look::WarRoom, false) => [0.0, 96.0, 128.0],
            _ => [255.0, 246.0, 214.0],
        }
    }

    fn line(self, dot: &Dot, ground: Rgb, (edge, unseen): (Edge, bool)) -> Rgb {
        if unseen && edge != Edge::Coast {
            return scale(ground, 0.72);
        }
        match (self.look, edge) {
            (Look::Painted, Edge::Coast) => self.lit([58.0, 45.0, 38.0]),
            (Look::Painted, Edge::Front) => self.lit([48.0, 34.0, 30.0]),
            (Look::Painted, _) => scale(ground, 0.7),
            (Look::OldAtlas, Edge::Coast) => [62.0, 42.0, 26.0],
            (Look::OldAtlas, Edge::Front) => [138.0, 32.0, 22.0],
            // A dotted line, as pens drew them.
            (Look::OldAtlas, _) if (dot.x + dot.y) % 8 < 5 => scale(ground, 0.45),
            (Look::OldAtlas, _) => ground,
            (Look::WarRoom, Edge::Coast) if self.dark => [104.0, 122.0, 138.0],
            (Look::WarRoom, Edge::Coast) => [70.0, 88.0, 104.0],
            (Look::WarRoom, Edge::Front) if self.dark => [255.0, 212.0, 128.0],
            (Look::WarRoom, Edge::Front) => [176.0, 52.0, 26.0],
            (Look::WarRoom, _) => scale(ground, 0.62),
        }
    }

    /// Painted colours in the dark are the same with less light.
    fn lit(self, colour: Rgb) -> Rgb {
        if self.dark { scale(colour, 0.84) } else { colour }
    }

    fn painted_water(self, dot: &Dot) -> Rgb {
        let (x, y) = place(dot);
        let wave = (noise(x / 46.0, y / 17.0) - 0.5) * 9.0 * dot.calm;
        let foam = if (0.62..0.70).contains(&dot.near) { 26.0 } else { 0.0 };
        self.open_sea().map(|part| part + dot.near * 46.0 + wave + foam)
    }

    fn painted_land(self, dot: &Dot, coat: &Coat) -> Rgb {
        let colour = if coat.dark {
            scale([38.0, 41.0, 48.0], 0.6 + dot.shade * 0.4)
        } else {
            scale(mix([226.0, 212.0, 176.0], coat.colour, 0.72), dot.shade)
        };
        self.lit(colour)
    }

    /// Old paper with stains, and fine lines along the coasts.
    fn inked_water(self, dot: &Dot) -> Rgb {
        let paper = self.paper(dot);
        let coast = dot.near > 0.16 && dot.y.is_multiple_of(5);
        if coast { scale(paper, 1.0 - dot.near * 0.34) } else { paper }
    }

    fn paper(self, dot: &Dot) -> Rgb {
        let (x, y) = place(dot);
        let stain = (noise(x / 210.0, y / 210.0) - 0.5) * 0.17 * dot.calm;
        let grain = (noise(x / 3.0, y / 3.0) - 0.5) * 0.05 * dot.calm;
        scale(self.open_sea(), 1.0 + stain + grain)
    }

    fn inked_land(self, dot: &Dot, coat: &Coat) -> Rgb {
        let paper = self.paper(dot);
        let slant = (dot.x + dot.y).is_multiple_of(6);
        if coat.dark {
            // Crossed pen strokes hide what nobody knows.
            let other = (dot.x + 6 - dot.y % 6).is_multiple_of(6);
            let hidden = scale(paper, if self.dark { 0.42 } else { 0.50 });
            return if slant || other { scale(hidden, 0.74) } else { hidden };
        }
        let tint = if self.dark { scale(coat.colour, 0.74) } else { coat.colour };
        let washed = mix(paper, tint, 0.52);
        // Hatching on the slopes away from the light.
        if slant && dot.shade < 0.97 { scale(washed, 0.80) } else { washed }
    }

    /// A chart with a grid and a glow along the coasts.
    fn charted_water(self, dot: &Dot) -> Rgb {
        let grid = dot.x.is_multiple_of(120) || dot.y.is_multiple_of(120);
        let (glow, line) = if self.dark { (24.0, 11.0) } else { (-26.0, -14.0) };
        let grid = if grid { line * dot.calm } else { 0.0 };
        self.open_sea().map(|part| part + dot.near * glow + grid)
    }

    fn charted_land(self, dot: &Dot, coat: &Coat) -> Rgb {
        if coat.dark {
            let hidden = if self.dark { [27.0, 33.0, 41.0] } else { [138.0, 150.0, 161.0] };
            return if dot.y.is_multiple_of(4) { scale(hidden, 0.88) } else { hidden };
        }
        let relief = 0.55 + dot.shade * 0.45;
        if self.dark {
            scale(mix([22.0, 30.0, 40.0], coat.colour, 0.46), relief)
        } else {
            scale(mix([238.0, 243.0, 246.0], coat.colour, 0.50), relief)
        }
    }
}

#[expect(clippy::cast_precision_loss, reason = "a map is a few thousand dots wide")]
const fn place(dot: &Dot) -> (f32, f32) {
    (dot.x as f32, dot.y as f32)
}

fn scale(colour: Rgb, by: f32) -> Rgb {
    colour.map(|part| part * by)
}

/// Something between two colours: all of the first at 0 and all of the second at 1.
fn mix(one: Rgb, other: Rgb, part: f32) -> Rgb {
    std::array::from_fn(|at| one[at] * (1.0 - part) + other[at] * part)
}
