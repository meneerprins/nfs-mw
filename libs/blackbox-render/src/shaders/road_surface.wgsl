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
    if light.variation.w > 0.5 {
        let place = road_place(in.uv, dx, dy, ux, uy, tx, ty);
        let v = road_variation(in.world.xy, place, mask, (*n).xy, relief, tex, spec);
        out.roughness += v.x;
        detail_scale = v.y;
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
    let wet = mix(1.0, 0.35, clamp(light.water.x, 0.0, 1.0));
    let retro = sum * light.paint.y * wet;
    return 2.0 * albedo * road_paint * retro / (vec3(1.0) + retro * 0.65);
}

