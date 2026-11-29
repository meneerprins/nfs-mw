// Road surface detail and road paint (F8): docs/specs/road-surface-detail.md. Appended to `normal.wgsl`, whose
// material group, `light` uniform and `Output` it uses, and to the local lights of `shadow_receiver_source`. `shade`
// runs any of it only while one of the three options (detail, paint, variation) is on for a road material, so with all
// off nothing changes.
@group(1) @binding(16) var road_detail_texture: texture_2d<f32>;
// Paint coverage of the pixel being shaded (0 off the paint or with the paint option off), set by `shade` and read by
// `wet_surface` and the retroreflection.
var<private> road_paint: f32;
// The declared paint mask of a contract texture (diffuse alpha, docs/specs/road-surface-detail.md `"Paint mask channel`"),
// kept by `shade` before it puts the stand-in reflection mask in the alpha.
var<private> road_alpha_mask: f32;
// Decoding ranges of the detail texture (`gpu/normal/detail.rs`): signed slopes and roughness offsets.
const ROAD_SLOPE_RANGE: f32 = 0.6;
const ROAD_ROUGHNESS_RANGE: f32 = 0.25;
// Mean squared slope of the stock detail field at strength 1 (4 mm texels): the highlight widening that stands in for it
// once it has faded, so a distant road keeps the same average gloss. And the photographed surface's slope variance finer
// than a texel (0.206^2 at 1 mm less 0.083^2), which always widens it.
const ROAD_SLOPE_VARIANCE: f32 = 0.0069;
const ROAD_SUBTEXEL_VARIANCE: f32 = 0.0356;
// Hex-tiling lattice points per detail repeat, and how sharply a lattice point's own tap dominates its cell.
const ROAD_LATTICE: f32 = 2.5;
const ROAD_SHARPNESS: f32 = 3.0;
// Roughness of the paint itself: smoother than asphalt, rougher than a film of water.
const ROAD_PAINT_ROUGHNESS: f32 = 0.70;
// Retroreflection lobe: 1 - cos(4 degrees), the angle between light and eye at which it falls to 1/e.
const ROAD_RETRO_WIDTH: f32 = 0.002436;

struct RoadShading { roughness: f32, variance: f32 };

fn road_surface_on() -> bool {
    return uv_offset.material.y > 0.5 && (light.road.w > 0.5 || light.paint.x > 0.5 || light.variation.w > 0.5);
}

// Paint coverage of a display-encoded diffuse texel. In the stock strips the darkest channel of asphalt stays below
// 0.33 (99.9th percentile 0.32) while white paint reaches 0.45-0.68, and yellow paint has red and green 0.2-0.4 above
// blue where asphalt stays within 0.06 (docs/specs/road-surface-detail.md, "Measured inputs").
fn road_paint_mask(c: vec3<f32>) -> f32 {
    let white = smoothstep(0.34, 0.44, min(c.r, min(c.g, c.b)));
    let yellow = smoothstep(0.10, 0.18, min(c.r, c.g) - c.b) * smoothstep(0.30, 0.40, max(c.r, c.g));
    return max(white, yellow);
}

// Three values in [0, 1) per lattice point.
fn road_random(p: vec2<i32>) -> vec3<f32> {
    return vec3(wet_hash(p), wet_hash(p + vec2(71, 13)), wet_hash(p + vec2(29, 97)));
}

// One lattice point's tap: the field turned and shifted by the point's own random values. Returns the slope in the
// unturned frame (the field's gradient turns back with the transpose) and the roughness offset.
fn road_tap(st: vec2<f32>, gx: vec2<f32>, gy: vec2<f32>, point: vec2<i32>) -> vec3<f32> {
    let r = road_random(point);
    let angle = 6.2831853 * r.x;
    let turn = mat2x2<f32>(cos(angle), sin(angle), -sin(angle), cos(angle));
    let centre = vec2(f32(point.x) + 0.5 * f32(point.y), 0.8660254 * f32(point.y)) / ROAD_LATTICE;
    let p = turn * (st - centre) + centre + r.yz;
    let t = textureSampleGrad(road_detail_texture, material_sampler, p, turn * gx, turn * gy);
    return vec3(transpose(turn) * (t.xy * ROAD_SLOPE_RANGE), t.z * ROAD_ROUGHNESS_RANGE);
}

// Detail field at `st` (repeats) with hex tiling: the three lattice points of the triangle around it each read the field
// at their own offset and turn, and the zero-mean taps blend with variance-preserving weights, so the repeat and the
// seams do not show and the blend does not flatten the relief.
fn road_detail(st: vec2<f32>, gx: vec2<f32>, gy: vec2<f32>) -> vec3<f32> {
    let lattice = st * ROAD_LATTICE;
    let skewed = vec2(lattice.x - lattice.y * 0.57735027, lattice.y * 1.15470054);
    let base = vec2<i32>(floor(skewed));
    let f = fract(skewed);
    var points = array<vec2<i32>, 3>(base, base + vec2(1, 0), base + vec2(0, 1));
    var w = vec3(1.0 - f.x - f.y, f.x, f.y);
    if f.x + f.y > 1.0 {
        points[0] = base + vec2(1, 1);
        w = vec3(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x);
    }
    w = pow(max(w, vec3(0.0)), vec3(ROAD_SHARPNESS));
    w /= max(w.x + w.y + w.z, 1e-6);
    let sum = road_tap(st, gx, gy, points[0]) * w.x + road_tap(st, gx, gy, points[1]) * w.y
        + road_tap(st, gx, gy, points[2]) * w.z;
    return sum / max(length(w), 1e-3);
}

// Detail, paint and variation of the pixel: perturbs the tangent-space normal `n`, the diffuse `tex` and specular
// `spec` (variation only), and returns the roughness changes. Derivatives are taken first: `shade` calls this in
// uniform control flow.
fn road_surface(in: Output, relief: Parallax, tex: ptr<function, vec4<f32>>, spec: ptr<function, vec4<f32>>,
    n: ptr<function, vec3<f32>>) -> RoadShading {
    let dx = dpdx(in.world);
    let dy = dpdy(in.world);
    let ux = dpdx(in.uv);
    let uy = dpdy(in.uv);
    let tx = dpdx(unit(in.tangent));
    let ty = dpdy(unit(in.tangent));
    // The paint mask: the declared alpha of a contract texture (`shade` keeps it), else the authored colour, before any
    // variation.
    var mask = 0.0;
    if uv_offset.material.y > 1.5 { mask = road_paint_mask((*tex).rgb); }
    if uv_offset.material.y > 2.5 { mask = road_alpha_mask; }
    var paint = 0.0;
    if light.paint.x > 0.5 { paint = mask; }
    road_paint = paint;
    var out = RoadShading(paint * min(ROAD_PAINT_ROUGHNESS - uv_offset.material.x, 0.0), 0.0);
    var detail_scale = 1.0;
    let place = road_place(in.uv, dx, dy, ux, uy, tx, ty);
    road_marker_cover = 0.0;
    road_leaf_tilt = vec2(0.0);
    if light.variation.w > 0.5 {
        let v = road_variation(in.world.xy, place, mask, (*n).xy, relief, tex, spec);
        out.roughness += v.x;
        detail_scale = v.y;
        // Leaves curl a little (`road_leaves`).
        if any(road_leaf_tilt != vec2(0.0)) { *n = unit(*n + vec3(road_leaf_tilt, 0.0)); }
    }
    // Raised markers on the yellow centre lines (Road paint material).
    if light.paint.x > 0.5 && light.paint.z > 0.5 && uv_offset.material.y > 1.5 {
        let marker = road_marker(in.uv, place);
        if marker.x > 0.0 {
            *tex = vec4(mix((*tex).rgb, ROAD_MARKER_COLOUR, marker.x), (*tex).a);
            *n = unit(mix(*n, unit(vec3(marker.yz, 1.0)), marker.x));
            out.roughness += marker.x * (ROAD_MARKER_ROUGHNESS - uv_offset.material.x - out.roughness);
            road_paint = max(road_paint, marker.x);
            road_marker_cover = marker.x;
        }
    }
    let strength = light.road.x * detail_scale;
    if strength <= 0.0 { return out; }
    // Repeats per metre; parallax moves the lookup with the relief it shifted the authored textures by.
    let world = in.world.xy + relief.world.xy;
    let st = world * light.road.y;
    let gx = dx.xy * light.road.y;
    let gy = dy.xy * light.road.y;
    // Fade on the pixel's footprint in detail texels (area mean, as anisotropic filtering covers the long axis), on
    // distance and on steep geometry, where a top-down projection would stretch.
    let texel = 1.0 / (f32(textureDimensions(road_detail_texture).x) * light.road.y);
    let footprint = sqrt(length(cross(dx, dy)));
    let distance = length(in.world - globals.camera_pos.xyz);
    let fade = (1.0 - smoothstep(4.0, 24.0, footprint / texel))
        * (1.0 - smoothstep(0.5 * light.road.z, light.road.z, distance))
        * smoothstep(0.80, 0.95, unit(in.normal).z);
    let detail = road_detail(st, gx, gy);
    let amount = strength * fade * (1.0 - paint);
    // A world slope tilts the normal against it, along the surface: as components of the tangent and binormal.
    let g = vec3(detail.xy, 0.0);
    let t = in.tangent;
    let b = in.binormal;
    let shift = vec2(-dot(g, t) / max(dot(t, t), 1e-8), -dot(g, b) / max(dot(b, b), 1e-8)) * amount;
    *n = unit(*n + vec3(shift, 0.0));
    out.roughness += detail.z * amount;
    out.variance = strength * strength * (ROAD_SUBTEXEL_VARIANCE + ROAD_SLOPE_VARIANCE * (1.0 - fade)) * (1.0 - paint);
    return out;
}

// Glass beads in road paint return light towards its source: a dry white line has a coefficient of retroreflected
// luminance of about 0.15-0.3 cd m^-2 lx^-1 (EN 1436), many times what a diffuse surface lit at a headlight's grazing
// angle gives. Each local light is reflected by its colour, without the cosine of diffuse light, in a narrow lobe around
// its own direction: only a light near the eye (the car's own headlights) reaches it. Water floods the beads.
fn road_retroreflection(world: vec3<f32>, normal: vec3<f32>, view: vec3<f32>, albedo: vec3<f32>) -> vec3<f32> {
    if shadow_data.local_options.x < 0.5 || light.paint.y <= 0.0 { return vec3(0.0); }
    let v = unit(view);
    let nn = unit(normal);
    var sum = vec3(0.0);
    for (var bucket = 0u; bucket < 4u; bucket++) {
      var mask = local_light_mask(world, bucket);
      loop {
        if mask == 0u { break; }
        let bit = firstTrailingBit(mask);
        mask &= mask - 1u;
        let i = bucket * 32u + bit;
        if i >= u32(shadow_data.local_options.x) { continue; }
        let source = shadow_data.local_positions[i];
        let delta = source.xyz - world;
        let distance2 = dot(delta, delta);
        if distance2 <= 0.000001 || distance2 >= source.w * source.w { continue; }
        let d = sqrt(distance2);
        let l = delta / d;
        let along = dot(l, v);
        if along < 1.0 - 6.0 * ROAD_RETRO_WIDTH || dot(nn, l) <= 0.0 { continue; }
        var cone = smoothstep(shadow_data.local_directions[i].w, shadow_data.local_colors[i].w,
            dot(-l, shadow_data.local_directions[i].xyz));
        if shadow_data.local_uppers[i].w > 0.5 {
            cone *= 1.0 - smoothstep(0.10, 0.30, dot(-l, shadow_data.local_uppers[i].xyz));
        }
        if cone <= 0.0 { continue; }
        var visibility = 1.0;
        if i < u32(shadow_data.local_options.y) && shadow_data.local_weights[i / 4u][i % 4u] > 0.0 {
            let projected = shadow_data.local_matrices[i] * vec4(world + nn * 0.012, 1.0);
            let p = projected.xyz / max(projected.w, 1e-6);
            let uv = p.xy * vec2(0.5, -0.5) + 0.5;
            let outside = projected.w <= 0.0 || p.z < 0.0 || p.z > 1.0 || any(uv < vec2(0.0)) || any(uv > vec2(1.0));
            if outside { continue; }
            visibility = mix(1.0, local_shadow_visibility(uv, p.z - 0.00003, i), shadow_data.local_weights[i / 4u][i % 4u]);
        }
        let falloff = pow(max(1.0 - distance2 / (source.w * source.w), 0.0), 2.0) / (1.0 + 0.04 * distance2);
        let lobe = exp(-(1.0 - along) / ROAD_RETRO_WIDTH);
        sum += shadow_data.local_colors[i].rgb * (cone * falloff * visibility * lobe);
      }
    }
    // Water floods the beads of paint; a raised marker's cube corners stand above it and stay bright.
    let wet = mix(mix(1.0, 0.35, clamp(light.water.x, 0.0, 1.0)), 1.0, road_marker_cover);
    let retro = sum * light.paint.y * wet * (1.0 + ROAD_MARKER_GAIN * road_marker_cover);
    return 2.0 * albedo * road_paint * retro / (vec3(1.0) + retro * 0.65);
}


// Raised markers (Botts' dots): retroreflectors 10 cm long and as wide as the line, 2 cm high, every 8 m along a
// continuous yellow line of a marking strip (a centre line). The line is found in the diffuse, so any layout works.
const ROAD_MARKER_SPACING: f32 = 8.0;
const ROAD_MARKER_HALF: f32 = 0.05;
const ROAD_MARKER_COLOUR: vec3<f32> = vec3(0.80, 0.62, 0.12);
const ROAD_MARKER_ROUGHNESS: f32 = 0.35;
// Cube-corner reflectors return many times what glass beads do.
const ROAD_MARKER_GAIN: f32 = 8.0;
// Marker coverage of the pixel, for the retroreflection.
var<private> road_marker_cover: f32;

// Yellow paint at `uv` of the full-size level (a smaller level blurs a 3-texel line into the asphalt).
fn road_yellow(uv: vec2<f32>) -> f32 {
    let c = textureSampleGrad(diffuse_texture, material_sampler, uv, vec2(0.0), vec2(0.0));
    var yellow = smoothstep(0.10, 0.18, min(c.r, c.g) - c.b);
    if uv_offset.material.y > 2.5 { yellow *= smoothstep(0.3, 0.6, c.a); }
    return yellow;
}

// Coverage and the dome's tilt (across, along) of the marker under the pixel.
fn road_marker(uv: vec2<f32>, place: RoadPlace) -> vec3<f32> {
    if place.lane <= 0.0 || place.per_v <= 0.0 { return vec3(0.0); }
    let along = uv.y * place.per_v;
    let index = round(along / ROAD_MARKER_SPACING);
    let dv = along - index * ROAD_MARKER_SPACING;
    if abs(dv) > 2.0 * ROAD_MARKER_HALF + place.footprint { return vec3(0.0); }
    // On the line: yellow here and, on average, at 0.4 and 0.8 m before and after at the same place across, so a line
    // that runs along the road (worn gaps allowed), not a hazard stripe across it. The marker takes the line's width (the
    // filtered yellow gives its edges).
    let v0 = index * ROAD_MARKER_SPACING / place.per_v;
    let reach = 0.4 / place.per_v;
    let here = road_yellow(uv);
    if here <= 0.0 { return vec3(0.0); }
    var along_line = 0.0;
    for (var k = -2; k <= 2; k++) {
        if k != 0 { along_line += 0.25 * road_yellow(vec2(uv.x, v0 + f32(k) * reach)); }
    }
    let line = here * smoothstep(0.3, 0.6, along_line);
    let edge = max(0.5 * place.footprint, 0.004);
    let cover = (1.0 - smoothstep(-edge, edge, abs(dv) - ROAD_MARKER_HALF)) * line;
    return vec3(cover, 0.0, 0.35 * clamp(dv / ROAD_MARKER_HALF, -1.0, 1.0));
}

// Fallen leaves: a jittered world grid of 16 cm cells, each holding a leaf with a chance that follows where leaves
// gather (kerbs, gutters, lane edges, quiet parts of junctions; not the wheel paths) and large patches of more or fewer.
const ROAD_LEAF_CELL: f32 = 0.16;
// A leaf covers on average 0.25 of its cell; leaves are on average as light as the asphalt under them (`ROAD_LEAF_LIFT`),
// and the asphalt where they may lie takes any expected excess, so the road keeps its mean.
const ROAD_LEAF_AREA: f32 = 0.25;
const ROAD_LEAF_LIFT: f32 = 0.0;
// The leaf's turn, size and hue are per cell; its tilt for the normal goes to `road_surface` here.
var<private> road_leaf_tilt: vec2<f32>;

fn road_leaf_colour(hue: f32) -> vec3<f32> {
    let brown = vec3(0.36, 0.22, 0.11);
    let ochre = vec3(0.58, 0.42, 0.14);
    let green = vec3(0.32, 0.34, 0.14);
    let dark = vec3(0.22, 0.14, 0.08);
    if hue < 0.35 { return mix(brown, dark, hue / 0.35); }
    if hue < 0.75 { return mix(brown, ochre, (hue - 0.35) / 0.4); }
    return mix(ochre, green, (hue - 0.75) / 0.25);
}

// Puts leaves on `colour` (display-encoded) and returns the roughness offset.
fn road_leaves(world: vec2<f32>, place: RoadPlace, path: f32, centre: f32, colour: ptr<function, vec3<f32>>) -> f32 {
    let fade = 1.0 - smoothstep(0.012, 0.04, place.footprint);
    if fade <= 0.0 { return 0.0; }
    let lane_edge = 1.0 - smoothstep(0.04, 0.2, min(place.u, 1.0 - place.u));
    let other = (1.0 - place.lane) * (1.0 - place.junction);
    let weight = max(max(place.lane * (lane_edge + 0.25 * centre) * (1.0 - path), 0.5 * place.junction), 0.3 * other);
    let chance = clamp(weight, 0.0, 1.0) * smoothstep(0.25, 0.75, road_noise(world, 30.0, 21.0)) * 0.6;
    if chance <= 0.0 { return 0.0; }
    let reference = min(road_luma(*colour), 0.3);
    let expected = ROAD_LEAF_AREA * chance * fade;
    let under = *colour * road_linear(-ROAD_LEAF_LIFT * expected / max(1.0 - expected, 0.1));
    let g = world / ROAD_LEAF_CELL;
    let base = vec2<i32>(floor(g - 0.5));
    var cover = 0.0;
    var leaf = vec3(0.0);
    var tilt = vec2(0.0);
    for (var k = 0; k < 4; k++) {
        let cell = base + vec2(k % 2, k / 2);
        let r = road_random(cell + vec2(311, 173));
        if r.x > chance { continue; }
        let r2 = road_random(cell + vec2(97, 541));
        let centre_at = (vec2<f32>(cell) + 0.25 + 0.5 * r2.xy) * ROAD_LEAF_CELL;
        let angle = 6.2831853 * r.y;
        let axis = vec2(cos(angle), sin(angle));
        let size = ROAD_LEAF_CELL * (0.32 + 0.3 * r2.z);
        let p = vec2(dot(world - centre_at, axis), dot(world - centre_at, vec2(-axis.y, axis.x))) / size;
        // An almond outline, wider towards the stem, and a short stem.
        let x = clamp(p.x, -1.0, 1.0);
        let half_width = 0.42 * pow(max(1.0 - x * x, 0.0), 0.8) * (1.0 + 0.25 * x);
        let d = max(abs(p.y) - half_width, abs(p.x) - 1.0) * size;
        let edge = max(place.footprint, 0.002);
        let here = 1.0 - smoothstep(-edge, edge, d);
        if here <= cover { continue; }
        cover = here;
        let shade = 0.775 + 0.45 * r.z;
        // Weathered leaves: their hue a little towards grey.
        let hue = mix(road_leaf_colour(fract(r.z * 7.31 + r2.x)), vec3(0.3), 0.4);
        leaf = hue / max(road_luma(hue), 1e-3) * reference * (1.0 + ROAD_LEAF_LIFT) * shade;
        // Curled up at the edges, with a crease along the midrib.
        let curl = 0.5 * p.y - 0.15 * sign(p.y);
        tilt = curl * vec2(-axis.y, axis.x);
    }
    let damp = clamp(light.water.x, 0.0, 1.0);
    leaf *= mix(1.0, 0.72, damp);
    cover *= fade;
    *colour = mix(mix(*colour, under, fade), leaf, cover);
    road_leaf_tilt = tilt * cover;
    return cover * mix(-0.1, -0.4, damp);
}