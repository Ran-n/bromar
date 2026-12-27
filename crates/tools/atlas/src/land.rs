/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/27 21:30:49.273160
+ Revised: 	2026/12/27 21:30:49.273160
*/

//! Reads the shapes of the land and fills them in.

use crate::globe::Globe;
use serde_json::Value;
use std::error::Error;

/// A closed line of longitudes and latitudes.
pub type Ring = Vec<(f32, f32)>;

/// Everything south of this is left out: nobody fights over Antarctica.
const SOUTH_END: f32 = -57.0;

fn pair(value: &Value) -> (f64, f64) {
    (value[0].as_f64().unwrap_or(0.0), value[1].as_f64().unwrap_or(0.0))
}

/// The outlines of all land.
pub fn rings(text: &str) -> Result<Vec<Ring>, Box<dyn Error>> {
    let file: Value = serde_json::from_str(text)?;
    let arcs = file["arcs"].as_array().ok_or("the file has no arcs")?;
    let (scale, shift) = (pair(&file["transform"]["scale"]), pair(&file["transform"]["translate"]));
    let unpack = |arc: &Value| {
        let mut pen = (0.0, 0.0);
        let steps = arc.as_array().into_iter().flatten().map(pair);
        steps
            .map(|(x, y)| {
                pen = (pen.0 + x, pen.1 + y);
                ((pen.0 * scale.0 + shift.0) as f32, (pen.1 * scale.1 + shift.1) as f32)
            })
            .collect()
    };
    let arcs: Vec<Ring> = arcs.iter().map(unpack).collect();
    let mut found = Vec::new();
    collect(&file["objects"]["land"], &arcs, &mut found);
    found.retain(|ring| ring.iter().any(|(_, latitude)| *latitude > SOUTH_END));
    Ok(found)
}

/// Follows collections and shapes down to lists of arc numbers.
fn collect(value: &Value, arcs: &[Ring], found: &mut Vec<Ring>) {
    if let Some(parts) = value["geometries"].as_array() {
        parts.iter().for_each(|part| collect(part, arcs, found));
    } else if value.is_object() {
        collect(&value["arcs"], arcs, found);
    } else if let Some(list) = value.as_array() {
        if list.iter().all(Value::is_i64) {
            found.push(join(list, arcs));
        } else {
            list.iter().for_each(|part| collect(part, arcs, found));
        }
    }
}

/// Joins arcs into one ring. A negative number means the arc runs backwards.
fn join(list: &[Value], arcs: &[Ring]) -> Ring {
    let mut ring = Ring::new();
    for number in list.iter().filter_map(Value::as_i64) {
        if number < 0 {
            ring.extend(arcs[!number as usize].iter().rev());
        } else {
            ring.extend(&arcs[number as usize]);
        }
    }
    ring
}

/// Marks every dot that lies on land.
pub fn fill(rings: &[Ring], globe: &Globe, (width, height): (usize, usize)) -> Vec<bool> {
    let mut crossings: Vec<Vec<f32>> = vec![Vec::new(); height];
    for ring in rings.iter().map(|ring| unroll(ring)) {
        // An outline over the edge of the map is drawn at both sides.
        for shift in [-360.0, 0.0, 360.0] {
            let dots: Vec<_> = ring.iter().map(|(x, y)| globe.dot((x + shift, *y))).collect();
            for (from, to) in dots.iter().zip(dots.iter().cycle().skip(1)) {
                cross(*from, *to, &mut crossings);
            }
        }
    }
    let mut ground = vec![false; width * height];
    for (row, line) in crossings.iter_mut().enumerate() {
        line.sort_by(f32::total_cmp);
        let (first, last) = globe.ends(row as f32 + 0.5);
        for ends in line.as_chunks::<2>().0 {
            let edge =
                |x: f32| row * width + (x.clamp(first, last).round().max(0.0) as usize).min(width);
            ground[edge(ends[0])..edge(ends[1])].fill(true);
        }
    }
    ground
}

/// Turns longitudes into degrees from the middle of the map that never jump from one edge to the
/// other.
fn unroll(ring: &[(f32, f32)]) -> Ring {
    let mut before = ring.first().map_or(0.0, |place| Globe::turned(place.0));
    let follow = |(longitude, latitude): &(f32, f32)| {
        let step = Globe::turned(*longitude) - before;
        before += step - (step / 360.0).round() * 360.0;
        (before, *latitude)
    };
    ring.iter().map(follow).collect()
}

/// Notes where a line crosses the middle of each row.
fn cross(from: (f32, f32), to: (f32, f32), crossings: &mut [Vec<f32>]) {
    let (top, low) = if from.1 < to.1 { (from, to) } else { (to, from) };
    let row_after = |y: f32| (y - 0.5).ceil().max(0.0) as usize;
    let end = row_after(low.1).min(crossings.len());
    for (row, line) in crossings.iter_mut().enumerate().take(end).skip(row_after(top.1)) {
        let part = (row as f32 + 0.5 - top.1) / (low.1 - top.1);
        line.push(top.0 + (low.0 - top.0) * part);
    }
}
