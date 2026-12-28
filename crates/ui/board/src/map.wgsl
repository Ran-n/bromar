// Draws the map at the size it has on the screen, so that coasts and borders stay sharp however
// near one looks. `canvas.rs` hands it what it needs. Colours go from 0 to 255 until the end, and
// lengths are in dots of the map.

struct Paint {
    /// The colour of the open sea, and the dots of the screen in one point of the desktop.
    sea: vec4<f32>,
    /// The look, whether it is dark, and how many regions there are.
    kind: vec4<u32>,
    /// For each region the colour of its holder, and then `holder + 256 dark + 512 outline`.
    coats: array<vec4<f32>, 136>,
}

@group(2) @binding(0) var<uniform> paint: Paint;
/// The region of each fine dot, and the nearest other one. There are two fine dots in one of the
/// map, each way.
@group(2) @binding(1) var marks: texture_2d<u32>;
/// How near land is, and the light on the hills.
@group(2) @binding(2) var relief: texture_2d<f32>;
@group(2) @binding(3) var smoothly: sampler;
/// The way to the nearest other region, up to five fine dots.
@group(2) @binding(4) var ways: texture_2d<f32>;

const PAINTED = 0u;
const OLD_ATLAS = 1u;
const CHOSEN = 1u;
const IN_REACH = 2u;

/// Where on the map the colour is for.
struct Spot {
    at: vec2<f32>,
    /// Dots of the map in one dot of the screen.
    grain: f32,
    near: f32,
    shade: f32,
    /// How far the edge of the map is, from 0 to 1 at 90 dots.
    calm: f32,
}

/// The region of a place, the one beyond the nearest border, and the way to it.
struct Sides {
    here: u32,
    beyond: u32,
    away: f32,
}

struct Coat {
    colour: vec3<f32>,
    holder: u32,
    unseen: bool,
    outline: u32,
}

fn is_dark() -> bool {
    return paint.kind.y == 1u;
}

fn is_land(region: u32) -> bool {
    return region < paint.kind.z;
}

fn coat_of(region: u32) -> Coat {
    let coat = paint.coats[region];
    let traits = u32(coat.w);
    return Coat(coat.rgb, traits & 255u, (traits & 256u) != 0u, traits >> 9u);
}

fn scatter(x: i32, y: i32) -> f32 {
    var mixed = bitcast<u32>(x * 374761393 + y * 668265263);
    mixed = (mixed ^ (mixed >> 13u)) * 1274126177u;
    return f32(mixed ^ (mixed >> 16u)) / 4294967295.0;
}

fn ripple(at: vec2<f32>) -> f32 {
    let low = floor(at);
    let corner = vec2<i32>(low);
    let part = (at - low) * (at - low) * (3.0 - 2.0 * (at - low));
    let top = mix(scatter(corner.x, corner.y), scatter(corner.x + 1, corner.y), part.x);
    let bottom = mix(scatter(corner.x, corner.y + 1), scatter(corner.x + 1, corner.y + 1), part.x);
    return mix(top, bottom, part.y);
}

/// Smooth disorder between 0 and 1.
fn noise(at: vec2<f32>) -> f32 {
    return ripple(at) * 0.55 + ripple(at * 2.1) * 0.28 + ripple(at * 4.3) * 0.17;
}

/// Finer hills that appear as one comes closer.
fn detail(spot: Spot) -> f32 {
    let strength = 1.0 - smoothstep(0.25, 0.8, spot.grain);
    if strength == 0.0 {
        return 0.0;
    }
    let one = spot.at / 7.0;
    let two = spot.at / 3.1;
    let light = vec2(0.35);
    let hills = (ripple(one) - ripple(one + light)) + 0.6 * (ripple(two) - ripple(two + light));
    return hills * strength * 0.16;
}

/// How much of a dot of the screen a line covers that is this wide and this far.
fn cover(half_width: f32, away: f32, grain: f32) -> f32 {
    return clamp((half_width - away) / grain + 0.5, 0.0, 1.0);
}

/// Lines at every multiple of `period`.
fn lines(along: f32, period: f32, grain: f32) -> f32 {
    let away = abs(fract(along / period + 0.5) - 0.5) * period;
    let half_width = min(0.5, 0.8 * grain * paint.sea.w);
    return cover(half_width, away, grain);
}

/// The strokes of a pen. More appear between them as one comes closer, so they stay fine.
fn strokes(along: f32, period: f32, grain: f32) -> f32 {
    let closer = max(log2(period / (grain * paint.sea.w * 12.0)), 0.0);
    let gap = period / exp2(floor(closer));
    let between = lines(along + gap / 2.0, gap, grain) * fract(closer);
    return max(lines(along, gap, grain), between);
}

fn slant(spot: Spot, way: f32) -> f32 {
    return strokes((spot.at.x + way * spot.at.y) * 0.70711, 4.2426, spot.grain);
}

/// Painted colours in the dark are the same with less light.
fn lit(colour: vec3<f32>) -> vec3<f32> {
    return colour * select(1.0, 0.84, is_dark());
}

/// Old paper with stains.
fn old_paper(spot: Spot) -> vec3<f32> {
    let stain = (noise(spot.at / 210.0) - 0.5) * 0.17;
    let grain = (noise(spot.at / 3.0) - 0.5) * 0.05;
    return paint.sea.rgb * (1.0 + (stain + grain) * spot.calm);
}

fn water(spot: Spot) -> vec3<f32> {
    if paint.kind.x == PAINTED {
        let wave = (noise(spot.at / vec2(46.0, 17.0)) - 0.5) * 9.0 * spot.calm;
        let foam = smoothstep(0.61, 0.63, spot.near) * (1.0 - smoothstep(0.69, 0.71, spot.near));
        return paint.sea.rgb + spot.near * 46.0 + wave + foam * 26.0;
    }
    if paint.kind.x == OLD_ATLAS {
        // Fine lines along the coasts.
        let coast = smoothstep(0.15, 0.17, spot.near) * strokes(spot.at.y, 5.0, spot.grain);
        return old_paper(spot) * (1.0 - spot.near * 0.34 * coast);
    }
    // A chart with a grid and a glow along the coasts.
    let grid = max(lines(spot.at.x, 120.0, spot.grain), lines(spot.at.y, 120.0, spot.grain));
    let light = select(vec2(-26.0, -14.0), vec2(24.0, 11.0), is_dark());
    return paint.sea.rgb + spot.near * light.x + grid * light.y * spot.calm;
}

fn painted_land(spot: Spot, coat: Coat) -> vec3<f32> {
    if coat.unseen {
        return lit(vec3(38.0, 41.0, 48.0) * (0.6 + spot.shade * 0.4));
    }
    return lit(mix(vec3(226.0, 212.0, 176.0), coat.colour, 0.72) * spot.shade);
}

fn inked_land(spot: Spot, coat: Coat) -> vec3<f32> {
    let paper = old_paper(spot);
    if coat.unseen {
        // Crossed pen strokes hide what nobody knows.
        let hidden = paper * select(0.50, 0.42, is_dark());
        return hidden * (1.0 - 0.26 * max(slant(spot, 1.0), slant(spot, -1.0)));
    }
    let washed = mix(paper, coat.colour * select(1.0, 0.74, is_dark()), 0.52);
    // Hatching on the slopes away from the light.
    let slope = 1.0 - smoothstep(0.96, 0.98, spot.shade);
    return washed * (1.0 - 0.20 * slope * slant(spot, 1.0));
}

fn charted_land(spot: Spot, coat: Coat) -> vec3<f32> {
    if coat.unseen {
        let hidden = select(vec3(138.0, 150.0, 161.0), vec3(27.0, 33.0, 41.0), is_dark());
        return hidden * (1.0 - 0.12 * strokes(spot.at.y, 4.0, spot.grain));
    }
    let ground = select(vec3(238.0, 243.0, 246.0), vec3(22.0, 30.0, 40.0), is_dark());
    let part = select(0.50, 0.46, is_dark());
    return mix(ground, coat.colour, part) * (0.55 + spot.shade * 0.45);
}

/// The line around the chosen region.
fn chosen() -> vec3<f32> {
    if !is_dark() && paint.kind.x == OLD_ATLAS {
        return vec3(150.0, 28.0, 18.0);
    }
    if !is_dark() && paint.kind.x > OLD_ATLAS {
        return vec3(0.0, 96.0, 128.0);
    }
    return vec3(255.0, 246.0, 214.0);
}

/// The line of a coast, or of the border between two holders.
fn strong_line(coast: bool) -> vec3<f32> {
    if paint.kind.x == PAINTED {
        return lit(select(vec3(48.0, 34.0, 30.0), vec3(58.0, 45.0, 38.0), coast));
    }
    if paint.kind.x == OLD_ATLAS {
        return select(vec3(138.0, 32.0, 22.0), vec3(62.0, 42.0, 26.0), coast);
    }
    if is_dark() {
        return select(vec3(255.0, 212.0, 128.0), vec3(104.0, 122.0, 138.0), coast);
    }
    return select(vec3(176.0, 52.0, 26.0), vec3(70.0, 88.0, 104.0), coast);
}

/// The line between two regions of one holder.
fn weak_line(spot: Spot, ground: vec3<f32>) -> vec3<f32> {
    if paint.kind.x == PAINTED {
        return ground * 0.7;
    }
    if paint.kind.x > OLD_ATLAS {
        return ground * 0.62;
    }
    // Dashes, as pens drew them: some 12 points long at any distance.
    let dash = 8.0 * exp2(round(log2(max(spot.grain * paint.sea.w, 0.01) / 0.7)));
    let along = abs(fract((spot.at.x + spot.at.y) / dash) - 0.5) * dash;
    return ground * (1.0 - 0.55 * cover(dash * 0.31, along, spot.grain * 1.4));
}

fn border(spot: Spot, ground: vec3<f32>, region: u32, beyond: u32) -> vec3<f32> {
    let coat = coat_of(region);
    let coast = !is_land(beyond);
    if coat.outline == CHOSEN {
        return chosen();
    }
    if coat.outline == IN_REACH {
        return mix(ground, chosen(), 0.55);
    }
    if coat.unseen && !coast {
        return ground * 0.72;
    }
    if coast || coat_of(beyond).holder != coat.holder {
        return strong_line(coast);
    }
    return weak_line(spot, ground);
}

/// The colour of a region, or of the water, this far from its border.
fn colour_of(spot: Spot, region: u32, beyond: u32, away: f32) -> vec3<f32> {
    if !is_land(region) {
        return water(spot);
    }
    let coat = coat_of(region);
    var ground: vec3<f32>;
    if paint.kind.x == PAINTED {
        ground = painted_land(spot, coat);
    } else if paint.kind.x == OLD_ATLAS {
        ground = inked_land(spot, coat);
    } else {
        ground = charted_land(spot, coat);
    }
    let wide = clamp(2.4 * spot.grain * paint.sea.w, 0.3, 2.2);
    let covered = cover(wide, away, spot.grain);
    if covered == 0.0 {
        return ground;
    }
    return mix(ground, border(spot, ground, region, beyond), covered);
}

/// Finds the border between the dots. Each dot weighs in the more the nearer it is, and the region
/// that weighs most has the place: that turns the stairs of the dots into smooth lines. All in fine
/// dots.
fn sides(at: vec2<f32>, far: f32) -> Sides {
    let size = vec2<i32>(textureDimensions(marks));
    let middle = vec2<i32>(floor(at));
    let off = at - floor(at) - 0.5;
    var weights = array(0.5 * (0.5 - off) * (0.5 - off), 0.75 - off * off, 0.5 * (0.5 + off) * (0.5 + off));
    var slopes = array(off - 0.5, -2.0 * off, off + 0.5);
    let centre = textureLoad(marks, clamp(middle, vec2(0), size - 1), 0).rg;
    var regions: array<u32, 9>;
    var pulls: array<vec3<f32>, 9>;
    var alone = true;
    for (var i = 0; i < 9; i++) {
        let step = vec2(i % 3, i / 3);
        regions[i] = textureLoad(marks, clamp(middle + step - 1, vec2(0), size - 1), 0).r;
        let wx = weights[step.x].x;
        let wy = weights[step.y].y;
        pulls[i] = vec3(wx * wy, slopes[step.x].x * wy, wx * slopes[step.y].y);
        alone = alone && regions[i] == centre.r;
    }
    if alone {
        return Sides(centre.r, centre.g, far);
    }
    var first = vec3(-1.0, 0.0, 0.0);
    var second = first;
    var here = centre.r;
    var beyond = centre.g;
    for (var i = 0; i < 9; i++) {
        var sum = vec3(0.0);
        var counted = false;
        for (var j = 0; j < 9; j++) {
            if regions[j] == regions[i] {
                counted = counted || j < i;
                sum += pulls[j];
            }
        }
        if counted {
            continue;
        }
        if sum.x > first.x {
            second = first;
            beyond = here;
            first = sum;
            here = regions[i];
        } else if sum.x > second.x {
            second = sum;
            beyond = regions[i];
        }
    }
    let lead = first - second;
    let close = min(lead.x / max(length(lead.yz), 0.3), 1.5);
    return Sides(here, beyond, mix(close, far, smoothstep(0.5, 1.0, far)));
}

fn to_linear(colour: vec3<f32>) -> vec3<f32> {
    let part = clamp(colour / 255.0, vec3(0.0), vec3(1.0));
    return select(pow((part + 0.055) / 1.055, vec3(2.4)), part / 12.92, part <= vec3(0.04045));
}

@fragment
fn fragment(@location(2) uv: vec2<f32>) -> @location(0) vec4<f32> {
    let size = vec2<f32>(textureDimensions(relief));
    let finer = f32(textureDimensions(marks).x) / size.x;
    let at = uv * size;
    let grain = max(fwidth(at.x), 0.001);
    let land = textureSampleLevel(relief, smoothly, uv, 0.0);
    let edge = min(at, size - at);
    var spot = Spot(at, grain, land.r, land.g * 1.2 + 0.4, min(min(edge.x, edge.y) / 90.0, 1.0));
    spot.shade += detail(spot);
    var found = sides(at * finer, textureSampleLevel(ways, smoothly, uv, 0.0).r * 5.0);
    found.away /= finer;
    var colour = colour_of(spot, found.here, found.beyond, found.away);
    // A dot of the screen across a border shows some of both sides.
    let own = clamp(found.away / grain + 0.5, 0.0, 1.0);
    if own < 1.0 {
        colour = mix(colour_of(spot, found.beyond, found.here, found.away), colour, own);
    }
    return vec4(to_linear(colour), 1.0);
}
