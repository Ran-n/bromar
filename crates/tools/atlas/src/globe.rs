/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.240620
+ Revised: 	2026/12/27 21:30:49.240620
*/

//! The Natural Earth projection, and places on a ball.

/// Longitude in the middle of the map. Its edges then fall in the Bering Strait.
const MIDDLE: f32 = 11.0;

/// Turns places into dots and back.
pub struct Globe {
    scale: f32,
    middle: (f32, f32),
}

impl Globe {
    pub fn new(width: usize, height: usize) -> Self {
        let scale = width as f32 / 5.48;
        Self { scale, middle: (width as f32 / 2.0, height as f32 / 2.0 + scale * 0.21) }
    }

    /// Degrees east of the middle of the map, between -180 and 180.
    pub fn turned(longitude: f32) -> f32 {
        (longitude - MIDDLE + 540.0).rem_euclid(360.0) - 180.0
    }

    /// The dot of a place, given in degrees [from the middle](Self::turned). It may lie beyond
    /// the edge of the map.
    pub fn dot(&self, (turned, latitude): (f32, f32)) -> (f32, f32) {
        let up = latitude.to_radians();
        let x = turned.to_radians() * stretch(up);
        (self.middle.0 + x * self.scale, self.middle.1 - rise(up) * self.scale)
    }

    /// The first and last dot of a row that lie on the globe. Beyond them it begins again.
    pub fn ends(&self, row: f32) -> (f32, f32) {
        let latitude = self.place((self.middle.0, row)).1;
        (self.dot((-180.0, latitude)).0, self.dot((180.0, latitude)).0)
    }

    /// The longitude and latitude of a dot.
    pub fn place(&self, (x, y): (f32, f32)) -> (f32, f32) {
        let wanted = (self.middle.1 - y) / self.scale;
        let mut up = wanted;
        for _ in 0..8 {
            let slope = (rise(up + 0.001) - rise(up - 0.001)) / 0.002;
            up -= (rise(up) - wanted) / slope;
        }
        let along = (x - self.middle.0) / self.scale / stretch(up);
        (along.to_degrees() + MIDDLE, up.to_degrees())
    }
}

fn stretch(up: f32) -> f32 {
    let (p2, p4) = (up * up, up.powi(4));
    0.8707 - 0.131_979 * p2 + p4 * (-0.013_791 + p4 * (0.003_971 * p2 - 0.001_529 * p4))
}

fn rise(up: f32) -> f32 {
    let (p2, p4) = (up * up, up.powi(4));
    up * (1.007_226 + p2 * (0.015_085 + p4 * (-0.044_475 + 0.028_874 * p2 - 0.005_916 * p4)))
}

/// A place as a point on a ball of size one.
pub fn on_ball((longitude, latitude): (f32, f32)) -> [f32; 3] {
    let (east, up) = (longitude.to_radians(), latitude.to_radians());
    [up.cos() * east.cos(), up.cos() * east.sin(), up.sin()]
}

/// Smooth disorder between 0 and 1.
pub fn noise(x: f32, y: f32) -> f32 {
    let one = |size: f32| smooth(x * size, y * size);
    one(1.0) * 0.55 + one(2.1) * 0.28 + one(4.3) * 0.17
}

fn smooth(x: f32, y: f32) -> f32 {
    let (left, top) = (x.floor(), y.floor());
    let ease = |part: f32| part * part * (3.0 - 2.0 * part);
    let (across, down) = (ease(x - left), ease(y - top));
    let corner = |dx: f32, dy: f32| scatter((left + dx) as i32, (top + dy) as i32);
    let row = |dy: f32| corner(0.0, dy) * (1.0 - across) + corner(1.0, dy) * across;
    row(0.0) * (1.0 - down) + row(1.0) * down
}

fn scatter(x: i32, y: i32) -> f32 {
    let mixed = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263)) as u32;
    let mixed = (mixed ^ (mixed >> 13)).wrapping_mul(1_274_126_177);
    (mixed ^ (mixed >> 16)) as f32 / u32::MAX as f32
}
