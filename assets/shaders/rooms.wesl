// A room behind a window (#2172), drawn on the flat pane at the back of the window's
// reveal. Nothing of it is modelled: each pixel follows its line of sight through
// the pane into a room of walls, floor, ceiling and a few boxes of furniture, and
// takes the colour of what it meets. So as one walks past, the room shifts behind
// its window as a room does.
//
// The pane is the plane z = 0 of the room's frame: x runs to the viewer's right from
// the pane's middle, y up from its lower edge, z out of the room towards the viewer,
// all in metres. `world_builder::rooms` writes each pane's place, size, lot and kind
// into the mesh.
//
// Light comes from three sides, which the caller puts together:
//
// - the sky's, through the window: less of it the deeper in (`sky`);
// - the sun's, where its line from a point reaches the window (`sun`);
// - the room's own lamp, where the pane's material glows (`glow`).

// `world_builder::rooms::STEP`, which a test pins: what a pane's lot and kind are counted in
// beside its width and height.
const ROOM_STEP: f32 = 64.0;

// `world_builder::rooms::RoomKind`, by number.
const KIND_SHOP: u32 = 1u;
const KIND_STRANGE: u32 = 2u;

// A pane as high as this (m) and no shop's is a hall's: nobody lives behind it.
const HALL_FROM: f32 = 2.9;

// What a pixel sees in the room.
struct RoomSeen {
    albedo: vec3<f32>,
    // How much of the material's glow it has.
    glow: f32,
    // Which way it faces, in the room's frame.
    normal: vec3<f32>,
    // How much of the sky's light on the facade reaches it.
    sky: f32,
    // Whether the sun does: 0 or 1.
    sun: f32,
}

// What a line of sight has met so far.
struct RoomHit {
    t: f32,
    normal: vec3<f32>,
    // What it is: one of the `IS_` below.
    what: u32,
    // The box's corner nearest the origin, to draw on it.
    lo: vec3<f32>,
    size: vec3<f32>,
}

const IS_WALL: u32 = 0u;
const IS_WOOD: u32 = 1u;
const IS_CLOTH: u32 = 2u;
const IS_LINEN: u32 = 3u;
const IS_SHELF: u32 = 4u;
const IS_LAMP: u32 = 5u;
const IS_GOODS: u32 = 6u;
const IS_STONE: u32 = 7u;

// Numbers of one's own for a room: `n` tells them apart.
fn room_draw(lot: f32, n: f32) -> f32 {
    var p = fract(vec3<f32>(lot * 0.1031 + n * 0.3719, lot * 0.1130 + n * 0.1717, n * 0.0973 + 0.37));
    p += dot(p, p.yzx + 33.33);
    return fract((p.x + p.y) * p.z);
}

fn room_draw2(lot: f32, cell: vec2<f32>) -> f32 {
    return room_draw(lot + cell.x * 7.13, cell.y * 3.71 + 11.0);
}

// The nearer of what was met and a box from `lo` to `hi`.
fn meet(hit: RoomHit, start: vec3<f32>, into: vec3<f32>, lo: vec3<f32>, hi: vec3<f32>, what: u32) -> RoomHit {
    let a = (lo - start) / into;
    let b = (hi - start) / into;
    let near = min(a, b);
    let far = max(a, b);
    let t = max(near.x, max(near.y, near.z));
    if t <= 0.0 || t >= hit.t || t > min(far.x, min(far.y, far.z)) {
        return hit;
    }
    let side = vec3<f32>(f32(near.x >= t), f32(near.y >= t && near.x < t), f32(near.z >= t && near.x < t && near.y < t));
    return RoomHit(t, -sign(into) * side, what, lo, hi - lo);
}

// What its walls are painted: one of the colours people paint walls.
fn room_paint(a: f32) -> vec3<f32> {
    switch u32(a * 6.0) {
        case 0u: { return vec3<f32>(0.66, 0.56, 0.40); }
        case 1u: { return vec3<f32>(0.42, 0.50, 0.36); }
        case 2u: { return vec3<f32>(0.38, 0.47, 0.54); }
        case 3u: { return vec3<f32>(0.62, 0.44, 0.20); }
        case 4u: { return vec3<f32>(0.50, 0.29, 0.20); }
        default: { return vec3<f32>(0.70, 0.66, 0.58); }
    }
}

// What a colour of the room's own cloth or goods is: a muted one, of any hue.
fn room_hue(a: f32, strength: f32) -> vec3<f32> {
    let hue = 0.5 + 0.5 * cos(6.2832 * (a + vec3<f32>(0.0, 0.33, 0.67)));
    let dyed = hue * hue * 0.75 + 0.06;
    return mix(vec3<f32>(0.62, 0.58, 0.52), dyed, strength);
}

// The room behind a pane `size` metres across and up, seen from `at` on it along
// `into`, where a pixel covers `pixel` metres; `sun` is the way to the sun. Both
// directions are in the room's frame.
fn room_seen(
    at: vec2<f32>,
    size: vec2<f32>,
    lot: f32,
    sort: u32,
    into: vec3<f32>,
    sun: vec3<f32>,
    pixel: f32,
) -> RoomSeen {
    let shop = sort == KIND_SHOP;
    let strange = sort == KIND_STRANGE;
    let hall = !shop && !strange && size.y > HALL_FROM;
    var paper = room_paint(room_draw(lot, 1.0)) * mix(0.8, 1.15, room_draw(lot, 2.0));
    if hall || strange {
        paper = vec3<f32>(0.50, 0.49, 0.47) * mix(0.7, 1.05, room_draw(lot, 2.0));
    }
    // Too far off to make anything out: what a room comes to in the mean.
    let plain = smoothstep(0.05, 0.13, pixel);
    var far: RoomSeen;
    far.albedo = paper * 0.55;
    far.glow = 0.62;
    far.normal = vec3<f32>(0.0, 0.0, 1.0);
    far.sky = 0.22;
    far.sun = 0.0;
    if plain >= 1.0 || into.z > -0.02 {
        return far;
    }

    // The room round the pane: a sill under it, a wall over it and to its sides.
    let tall = select(2.75, 3.3, shop);
    let head = 0.35;
    let sill = clamp(tall - head - size.y, 0.05, 1.0);
    let wide = size.x * 0.5 + mix(0.35, 1.2, room_draw(lot, 3.0));
    let shift = (room_draw(lot, 4.0) - 0.5) * 0.6;
    var deep = select(mix(3.0, 4.6, room_draw(lot, 5.0)), mix(4.5, 6.5, room_draw(lot, 5.0)), shop);
    if hall {
        deep = mix(8.0, 11.0, room_draw(lot, 5.0));
    }
    let lo = vec3<f32>(shift - wide, -sill, -deep);
    let hi = vec3<f32>(shift + wide, size.y + head, 0.0);

    let start = vec3<f32>(at, 0.0);
    // Never quite along an axis, or a box would be met at 0 / 0.
    let way = select(into, vec3<f32>(1.0e-4), abs(into) < vec3<f32>(1.0e-4));
    let out = (select(lo, hi, way > vec3<f32>(0.0)) - start) / way;
    var hit: RoomHit;
    hit.t = min(out.x, min(out.y, out.z));
    hit.what = IS_WALL;
    hit.normal = -sign(way) * vec3<f32>(
        f32(out.x <= hit.t),
        f32(out.y <= hit.t && out.x > hit.t),
        f32(out.z <= hit.t && out.x > hit.t && out.y > hit.t),
    );

    // What stands in it. `a` runs along the room's width, from 0 to 1.
    let ground = lo.y;
    let back = lo.z;
    let broad = hi.x - lo.x;
    let turned = room_draw(lot, 6.0) < 0.5;
    let kind = room_draw(lot, 7.0);
    let bulb = vec3<f32>(mix(lo.x, hi.x, select(0.58, 0.42, turned)), hi.y - 0.75, back * 0.52);
    if shop {
        // Shelves of goods along the back and one side, a counter, a table of goods.
        hit = meet(hit, start, way, vec3<f32>(lo.x + 0.1, ground, back), vec3<f32>(hi.x - 0.1, ground + 2.3, back + 0.4), IS_SHELF);
        let side = select(lo.x, hi.x - 0.4, turned);
        hit = meet(hit, start, way, vec3<f32>(side, ground, back + 0.5), vec3<f32>(side + 0.4, ground + 2.0, back * 0.25), IS_SHELF);
        let desk = select(hi.x - 1.5, lo.x + 0.9, turned);
        hit = meet(hit, start, way, vec3<f32>(desk, ground, back * 0.7), vec3<f32>(desk + 0.6, ground + 1.0, back * 0.3), IS_WOOD);
        let stand = mix(lo.x, hi.x, 0.5) - 0.6;
        hit = meet(hit, start, way, vec3<f32>(stand, ground, -1.5), vec3<f32>(stand + 1.2, ground + 0.7, -0.7), IS_WOOD);
        hit = meet(hit, start, way, vec3<f32>(stand + 0.1, ground + 0.7, -1.35), vec3<f32>(stand + 0.45, ground + 1.05, -0.95), IS_GOODS);
        hit = meet(hit, start, way, vec3<f32>(stand + 0.6, ground + 0.7, -1.4), vec3<f32>(stand + 1.05, ground + 0.92, -0.85), IS_GOODS);
    } else if strange {
        // Plinths of two heights before a taller one: whose, nobody knows.
        let one = mix(lo.x, hi.x, 0.22);
        let two = mix(lo.x, hi.x, 0.74);
        let most = hi.y - ground;
        hit = meet(hit, start, way, vec3<f32>(one - 0.3, ground, back * 0.55), vec3<f32>(one + 0.3, ground + most * 0.45, back * 0.55 + 0.6), IS_STONE);
        hit = meet(hit, start, way, vec3<f32>(two - 0.22, ground, back * 0.4), vec3<f32>(two + 0.22, ground + most * 0.3, back * 0.4 + 0.44), IS_STONE);
        hit = meet(hit, start, way, vec3<f32>(bulb.x - 0.5, ground, back + 0.2), vec3<f32>(bulb.x + 0.5, ground + most * 0.8, back + 0.7), IS_STONE);
    } else if hall {
        // Piers along both sides, crates between them.
        for (var i = 0; i < 2; i++) {
            let z = back * (0.3 + 0.4 * f32(i));
            hit = meet(hit, start, way, vec3<f32>(lo.x, ground, z - 0.2), vec3<f32>(lo.x + 0.35, hi.y, z + 0.2), IS_STONE);
            hit = meet(hit, start, way, vec3<f32>(hi.x - 0.35, ground, z - 0.2), vec3<f32>(hi.x, hi.y, z + 0.2), IS_STONE);
        }
        let pile = mix(lo.x + 0.6, hi.x - 1.9, room_draw(lot, 8.0));
        hit = meet(hit, start, way, vec3<f32>(pile, ground, back * 0.62), vec3<f32>(pile + 1.2, ground + 1.1, back * 0.62 + 1.2), IS_WOOD);
        hit = meet(hit, start, way, vec3<f32>(pile + 0.15, ground + 1.1, back * 0.62 + 0.1), vec3<f32>(pile + 1.0, ground + 1.9, back * 0.62 + 0.95), IS_WOOD);
        hit = meet(hit, start, way, vec3<f32>(pile + 1.4, ground, back * 0.55), vec3<f32>(pile + 2.3, ground + 0.9, back * 0.55 + 0.9), IS_WOOD);
    } else {
        // A shelf or a wardrobe at the back, to one side.
        let high = mix(1.2, 2.1, room_draw(lot, 8.0));
        let shelf = select(lo.x + 0.1, hi.x - 1.2, turned);
        let stuff = select(IS_WOOD, IS_SHELF, room_draw(lot, 9.0) < 0.65);
        hit = meet(hit, start, way, vec3<f32>(shelf, ground, back), vec3<f32>(shelf + 1.1, ground + high, back + 0.38), stuff);
        let other = select(hi.x - 1.0, lo.x, turned);
        if kind < 0.4 {
            // A table with two chairs.
            let t = vec3<f32>(bulb.x, ground + 0.74, bulb.z);
            hit = meet(hit, start, way, t - vec3<f32>(0.65, 0.05, 0.42), t + vec3<f32>(0.65, 0.0, 0.42), IS_WOOD);
            hit = meet(hit, start, way, t - vec3<f32>(0.06, 0.74, 0.06), t + vec3<f32>(0.06, 0.0, 0.06), IS_WOOD);
            hit = meet(hit, start, way, t + vec3<f32>(-1.08, -0.74, -0.2), t + vec3<f32>(-0.68, -0.28, 0.2), IS_WOOD);
            hit = meet(hit, start, way, t + vec3<f32>(-1.12, -0.28, -0.2), t + vec3<f32>(-1.06, 0.24, 0.2), IS_WOOD);
            hit = meet(hit, start, way, t + vec3<f32>(0.68, -0.74, -0.2), t + vec3<f32>(1.08, -0.28, 0.2), IS_WOOD);
            hit = meet(hit, start, way, t + vec3<f32>(1.06, -0.28, -0.2), t + vec3<f32>(1.12, 0.24, 0.2), IS_WOOD);
            hit = meet(hit, start, way, t + vec3<f32>(-0.12, 0.0, -0.1), t + vec3<f32>(0.1, 0.2, 0.1), IS_LINEN);
        } else if kind < 0.75 {
            // A settee along the other side, a low table before it.
            hit = meet(hit, start, way, vec3<f32>(other, ground, back + 0.6), vec3<f32>(other + 0.9, ground + 0.42, back + 2.4), IS_CLOTH);
            let rest = select(other + 0.68, other, turned);
            hit = meet(hit, start, way, vec3<f32>(rest, ground + 0.42, back + 0.6), vec3<f32>(rest + 0.22, ground + 0.85, back + 2.4), IS_CLOTH);
            hit = meet(hit, start, way, vec3<f32>(bulb.x - 0.3, ground + 0.32, back + 0.95), vec3<f32>(bulb.x + 0.3, ground + 0.38, back + 2.0), IS_WOOD);
        } else {
            // A bed, its pillow at the back.
            let bed = select(other - 0.1, other, turned);
            hit = meet(hit, start, way, vec3<f32>(bed, ground, back + 0.05), vec3<f32>(bed + 1.1, ground + 0.5, back + 2.05), IS_CLOTH);
            hit = meet(hit, start, way, vec3<f32>(bed + 0.15, ground + 0.5, back + 0.1), vec3<f32>(bed + 0.95, ground + 0.62, back + 0.5), IS_LINEN);
            hit = meet(hit, start, way, vec3<f32>(bed - 0.02, ground, back), vec3<f32>(bed + 1.12, ground + 1.0, back + 0.05), IS_WOOD);
        }
    }
    // The lamp on its cord.
    let shade = vec3<f32>(0.19, 0.11, 0.19);
    hit = meet(hit, start, way, bulb - shade, bulb + shade, IS_LAMP);
    hit = meet(hit, start, way, bulb + vec3<f32>(-0.01, 0.0, -0.01), vec3<f32>(bulb.x + 0.01, hi.y, bulb.z + 0.01), IS_WOOD);

    let p = start + way * hit.t;
    let n = hit.normal;
    var seen: RoomSeen;
    seen.normal = n;
    // How fine a pattern still shows: it goes before it shimmers.
    let fine = 1.0 - smoothstep(0.008, 0.03, pixel);

    let lived_in = !shop && !hall && !strange;
    let wood = mix(vec3<f32>(0.34, 0.20, 0.10), vec3<f32>(0.52, 0.36, 0.21), room_draw(lot, 10.0));
    var albedo = paper;
    if hit.what == IS_WALL {
        if n.y > 0.5 {
            // Boards, and a rug on them.
            let board = floor(p.x / 0.16);
            albedo = wood * mix(1.0, 0.82 + 0.36 * room_draw2(lot, vec2<f32>(board, 3.0)), fine);
            if hall || strange {
                albedo = vec3<f32>(0.36, 0.35, 0.34);
            }
            let on = abs(p.xz - vec2<f32>(bulb.x, back * 0.5)) - vec2<f32>(0.95, 0.75);
            let edge = max(on.x, on.y);
            if edge < 0.0 && lived_in {
                let rug = room_hue(room_draw(lot, 11.0), 0.45) * 0.6;
                albedo = select(rug, rug * 1.5 + 0.08, edge > -0.14 && edge < -0.07);
            }
        } else if n.y < -0.5 {
            albedo = vec3<f32>(0.74, 0.72, 0.68);
        } else {
            let along = select(p.x - lo.x, -p.z, abs(n.x) > 0.5);
            // A skirting, and a strip along the top.
            if p.y < ground + 0.12 || p.y > hi.y - 0.06 {
                albedo = mix(paper, vec3<f32>(0.72, 0.69, 0.63), 0.75);
            } else if lived_in {
                // Pictures, one to a stretch of wall.
                let cell = floor(along / 1.25);
                let own = room_draw2(lot, vec2<f32>(cell, 5.0 + 4.0 * n.x));
                let q = vec2<f32>(along - (cell + 0.5) * 1.25, p.y - ground - 1.62);
                let half = vec2<f32>(mix(0.16, 0.34, fract(own * 7.0)), mix(0.16, 0.28, fract(own * 13.0)));
                let off = max(abs(q.x) - half.x, abs(q.y) - half.y);
                if own < 0.6 && off < 0.0 {
                    let sky_part = smoothstep(-0.02, 0.02, q.y - 0.05 * sin(q.x * 14.0 + own * 40.0));
                    let painted = mix(room_hue(fract(own * 23.0), 0.5) * 0.5, room_hue(fract(own * 31.0), 0.35), sky_part);
                    albedo = select(painted, wood * 0.6, off > -0.035);
                }
            }
        }
    } else if hit.what == IS_WOOD {
        albedo = wood * mix(0.75, 1.0, n.y * 0.5 + 0.5);
    } else if hit.what == IS_CLOTH {
        albedo = room_hue(room_draw(lot, 12.0), 0.5) * 0.65;
    } else if hit.what == IS_LINEN {
        albedo = vec3<f32>(0.78, 0.75, 0.70);
    } else if hit.what == IS_STONE {
        albedo = paper * 0.8;
    } else if hit.what == IS_GOODS {
        albedo = room_hue(room_draw(lot, 13.0) + hit.lo.x, 0.85);
    } else if hit.what == IS_SHELF {
        // Boards across, and what stands on them: each its own breadth, height and
        // colour.
        let along = select(p.x, p.z, abs(n.x) > 0.5) + 20.0;
        let up = (p.y - ground) / 0.38;
        let row = floor(up);
        let rise = (up - row) * 0.38;
        albedo = wood * 0.9;
        if abs(n.y) < 0.5 && rise > 0.035 {
            let step = select(0.055, 0.19, shop);
            let cell = floor(along / step);
            let own = room_draw2(lot, vec2<f32>(cell, row));
            let stands = mix(0.17, 0.31, fract(own * 17.0));
            albedo = wood * 0.28;
            if rise < stands && own > 0.12 {
                let goods = room_hue(own * 3.0, select(0.45, 0.7, shop)) * mix(0.45, 1.0, fract(own * 29.0));
                albedo = mix(wood * 0.5 + 0.1, goods, max(fine, 0.35));
            }
        }
    }
    // Where two surfaces of the room meet, each keeps light from the other.
    if hit.what == IS_WALL {
        let off = min(p - lo, hi - p) + abs(n) * 9.0;
        // But not at the window's own side, which is open.
        let corner = min(off.x, min(off.y, p.z - lo.z + abs(n.z) * 9.0));
        albedo *= 0.62 + 0.38 * smoothstep(0.0, 0.75, corner);
    } else {
        albedo *= 0.70 + 0.30 * smoothstep(0.0, 0.5, p.y - ground);
    }
    seen.albedo = albedo;

    // The sky's light comes in by the window: by how much of it a point sees.
    let middle = vec3<f32>(0.0, size.y * 0.5, 0.0);
    let to_window = middle - p;
    let gap = max(length(to_window), 0.3);
    let faces = max(dot(n, to_window) / gap, 0.0);
    let pane = size.x * size.y;
    seen.sky = min(0.06 + 0.85 * (0.25 + 0.75 * faces) * pane / (pane + 1.6 * gap * gap), 0.9);

    // The sun's, where the way to it goes out through the pane.
    seen.sun = 0.0;
    if sun.z > 0.03 {
        let through = p.xy - sun.xy * (p.z / sun.z);
        if abs(through.x) < size.x * 0.5 && through.y > 0.0 && through.y < size.y {
            seen.sun = 1.0;
        }
    }

    // The lamp's: a pool under it, and what the walls give back.
    let to_lamp = bulb - p;
    let reach = max(length(to_lamp), 0.25);
    let lit = max(dot(n, to_lamp) / reach, 0.0);
    seen.glow = 0.26 + 1.75 * lit / (0.55 + 0.50 * reach * reach);
    if hit.what == IS_LAMP {
        seen.albedo = vec3<f32>(0.9, 0.86, 0.78);
        seen.glow = 2.2;
    }

    // Into the mean as it goes off.
    seen.albedo = mix(seen.albedo, far.albedo, plain);
    seen.glow = mix(seen.glow, far.glow, plain);
    seen.sky = mix(seen.sky, far.sky, plain);
    return seen;
}
