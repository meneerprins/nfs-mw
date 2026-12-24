// A rolling ball of burning nitrous: a turbulent volume around a curved path, marched in metres from the nozzle.
// The turbulence is the tiling volume of flames/turbulence.rs.

struct Globals {
    view_proj: mat4x4<f32>, camera_pos: vec4<f32>, light_dir: vec4<f32>,
    fog_color: vec4<f32>, fog_range: vec4<f32>,
};
struct FlameView {
    inverse_view_proj: mat4x4<f32>,
    region: vec4<f32>,
};
@group(0) @binding(0) var<uniform> globals: Globals;
@group(2) @binding(0) var scene_depth: texture_depth_2d;
@group(2) @binding(1) var<uniform> view: FlameView;
@group(2) @binding(2) var backdrop: texture_2d<f32>;
@group(2) @binding(3) var turbulence: texture_3d<f32>;
@group(2) @binding(4) var tiling: sampler;

struct VsOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) world: vec3<f32>,
    // xyz from the nozzle in metres unless noted.
    @location(1) @interpolate(flat) nozzle: vec4<f32>,  // world position, radius of the pipe
    @location(2) @interpolate(flat) control: vec4<f32>, // middle of the curve, widest radius of the gas
    @location(3) @interpolate(flat) tip: vec4<f32>,     // end of the curve, its length
    @location(4) @interpolate(flat) span: vec4<f32>,    // front, back, density, turbulence
    @location(5) @interpolate(flat) flow: vec4<f32>,    // time, seed, heat of the core, intensity
    @location(6) @interpolate(flat) root: vec4<f32>,
    @location(7) @interpolate(flat) tail: vec4<f32>,
    @location(8) @interpolate(flat) plane: vec4<f32>,
    @location(9) @interpolate(flat) low: vec3<f32>,
    @location(10) @interpolate(flat) high: vec3<f32>,
    @location(11) @interpolate(flat) chaos: vec4<f32>,  // unevenness of the burning
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32,
    @location(0) m0: vec4<f32>, @location(1) m1: vec4<f32>,
    @location(2) m2: vec4<f32>, @location(3) m3: vec4<f32>,
    @location(4) nozzle: vec4<f32>, @location(5) control: vec4<f32>,
    @location(6) tip: vec4<f32>, @location(7) span: vec4<f32>, @location(8) flow: vec4<f32>,
    @location(11) chaos: vec4<f32>, @location(12) root: vec4<f32>, @location(13) tail: vec4<f32>, @location(14) plane: vec4<f32>) -> VsOut {
    let corners = array<vec3<f32>, 8>(
        vec3<f32>(-0.5, -0.5, -0.5), vec3<f32>(0.5, -0.5, -0.5),
        vec3<f32>(0.5, 0.5, -0.5), vec3<f32>(-0.5, 0.5, -0.5),
        vec3<f32>(-0.5, -0.5, 0.5), vec3<f32>(0.5, -0.5, 0.5),
        vec3<f32>(0.5, 0.5, 0.5), vec3<f32>(-0.5, 0.5, 0.5));
    let indices = array<u32, 36>(0,2,1,0,3,2, 4,5,6,4,6,7, 0,1,5,0,5,4,
        3,7,6,3,6,2, 0,4,7,0,7,3, 1,2,6,1,6,5);
    let half_size = 0.5 * vec3<f32>(m0.x, m1.y, m2.z);
    var out: VsOut;
    out.world = m3.xyz + corners[indices[index]] * 2.0 * half_size;
    out.clip = globals.view_proj * vec4<f32>(out.world, 1.0);
    out.nozzle = nozzle; out.control = control; out.tip = tip;
    out.span = span; out.flow = flow;
    out.root = root; out.tail = tail; out.plane = plane; out.chaos = chaos;
    let centre = m3.xyz - nozzle.xyz;
    out.low = centre - half_size;
    out.high = centre + half_size;
    return out;
}

fn eddies(at: vec3<f32>) -> vec4<f32> {
    return textureSampleLevel(turbulence, tiling, at, 0.0) * 2.55 - 1.275;
}

struct Gas {
    light: vec3<f32>,
    density: f32,
};

const NOTHING = Gas(vec3<f32>(0.0), 0.0);

// Gas leaves the pipe fast and is braked by the air, so its age at a point of the path follows from drag alone. Every
// property of the flame is drawn once, when the gas leaves, and travels with it: bursts, gaps and kinks run down it.
const BRAKING: f32 = 15.0;
const BRAKED: f32 = 0.80;

fn dice(cell: i32, salt: u32) -> f32 {
    var h = bitcast<u32>(cell) * 0x9e3779b9u ^ salt * 0x85ebca6bu;
    h = (h ^ (h >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    return f32((h ^ (h >> 15u)) >> 8u) / 16777216.0;
}

/// A value that wanders between 0 and 1, about once per unit of `at`.
fn wander(at: f32, salt: u32) -> f32 {
    let cell = floor(at);
    let f = at - cell;
    return mix(dice(i32(cell), salt), dice(i32(cell) + 1, salt), f * f * (3.0 - 2.0 * f));
}

/// Fuel in the gas that left the pipe at `born`: mostly bursts, now and then next to nothing. As in Fireball::supply.
fn supply(born: f32, salt: u32) -> f32 {
    let mixed = 0.50 * wander(born * 41.0, salt) + 0.28 * wander(born * 97.0, salt + 1u) + 0.22 * wander(born * 13.0, salt + 2u);
    return 0.05 + 1.45 * smoothstep(0.32, 0.68, mixed);
}

fn sample_gas(in: VsOut, p: vec3<f32>) -> Gas {
    let control = in.control.xyz;
    let tip = in.tip.xyz;
    // Nearest point of the curve: project on the chord, then refine.
    let bow = tip - 2.0 * control;
    var s = clamp(dot(p, tip) / dot(tip, tip), 0.0, 1.0);
    for (var i = 0; i < 3; i++) {
        let slope = 2.0 * control + 2.0 * bow * s;
        let miss = 2.0 * control * s + bow * s * s - p;
        s = clamp(s - dot(miss, slope) / max(dot(slope, slope), 1e-6), 0.0, 1.0);
    }
    let tangent = normalize(2.0 * control + 2.0 * bow * s + vec3<f32>(1e-6));
    var away = p - (2.0 * control * s + bow * s * s);
    let behind = dot(p, normalize(control));
    if s >= 1.0 || (s <= 0.0 && behind < -0.004) { return NOTHING; }
    let widest = in.control.w;
    let opening = 1.2 * in.nozzle.w + widest * 2.7 * s;
    let limit = 2.0 * min(opening, 1.2 * widest) + widest * 2.2 * s;
    let rim = length(away) / limit;
    if rim >= 1.0 { return NOTHING; }

    let time = in.flow.x;
    let salt = u32(in.flow.y * 4096.0);
    let rough = in.span.w;
    let erratic = in.chaos.x;
    let born = time + log(1.0 - BRAKED * s) / BRAKING;
    let fuel = mix(1.0, supply(born, salt), min(erratic, 1.0)) * mix(1.0, supply(born * 1.7, salt + 9u), max(erratic - 1.0, 0.0));

    // The stream stays a stream until it breaks up, sooner or later, and only then flares.
    let breakup = 0.02 + 0.17 * wander(born * 33.0, salt + 3u) * mix(0.5, 1.0, erratic);
    let flare = smoothstep(breakup, breakup + 0.26, s);
    var radius = mix(in.nozzle.w * (0.72 + 1.2 * s), widest * (0.30 + 0.72 * fuel) * (1.0 - 0.58 * s), flare);

    // However early it breaks up, gas that moves this fast opens in a cone.
    radius = min(radius, opening);

    // A frame that turns with the path, so the gas is carried round the bend instead of through it.
    let side = normalize(cross(tangent, vec3<f32>(0.0, 0.13, 1.0)));
    let up = cross(side, tangent);
    // Kinks: the stream leaves in a slightly different direction every time, and that error grows on the way.
    let kink = vec2<f32>(wander(born * 37.0, salt + 4u) + 0.6 * wander(born * 83.0, salt + 5u),
        wander(born * 34.0, salt + 6u) + 0.6 * wander(born * 79.0, salt + 7u)) - 0.8;
    away -= (side * kink.x + up * kink.y) * widest * 1.75 * erratic * pow(s, 1.2);
    // What burns longest is hottest and rises.
    away -= up * widest * 0.35 * s * s;

    // Coordinates that travel with the gas. Its strands spread as it does, so from behind they shoot out of the pipe.
    let across = vec2<f32>(dot(away, side), dot(away, up));
    let q = vec3<f32>(across * mix(1.5, pow(0.150 / max(radius, 0.05), 0.75), flare), min(behind, 0.0) * f32(s <= 0.0) - born * 6.8) + in.flow.y * vec3<f32>(0.37, 0.61, 0.83);
    let big = eddies(q * vec3<f32>(1.7, 1.7, 1.15));
    // Curls fold over themselves as they age.
    let folded = q + big.xyz * vec3<f32>(0.085, 0.085, 0.06) * (0.3 + 1.0 * flare);
    let curl = eddies(folded * vec3<f32>(2.7, 2.7, 1.25) + 0.41);
    let wisp = eddies((folded + curl.xyz * 0.030) * vec3<f32>(5.6, 5.6, 2.0) + 0.17).a;

    let r = length(across + big.xy * radius * 0.75 * rough * flare) / radius;
    let ragged = 0.16 * curl.a;
    let arrived = 1.0 - smoothstep(in.span.x - 0.22, in.span.x + 0.02, s + ragged);
    let left = smoothstep(in.span.y - 0.03, in.span.y + 0.24, s + ragged);
    let life = arrived * left;
    if life <= 0.0 { return NOTHING; }

    // Fuel left to burn: the lean parts go out first, which cuts the flame into tongues and loose pieces.
    let burnt = smoothstep(0.26, 1.0, s) * mix(1.60, 0.88, clamp(fuel, 0.0, 1.0));
    let torn = rough * mix(0.22, 1.0, flare);
    let rich = 1.0 - r + torn * (0.80 * big.z + 0.80 * curl.a + 0.36 * wisp) - burnt;
    if rich <= 0.0 && flare > 0.0 && s > 0.1 { return NOTHING; }
    // Gas burns where it meets air: in thin, folded sheets around the rich inside, not all through.
    let edge = (rich - 0.22) / 0.20;
    let sheet = exp(-edge * edge);
    let crease = clamp(1.0 - 1.5 * abs(0.70 * curl.a + 0.48 * wisp), 0.0, 1.0);
    let thread = crease * crease * crease * smoothstep(0.05, 0.45, rich);
    let body = smoothstep(0.0, 1.0, rich);

    // The stream itself: a hard blue-white cone, streaked along its length and never quite steady.
    let stream = (1.0 - flare) * exp(-2.6 * r * r) * (0.25 + 0.75 * fuel) * clamp(1.0 + 1.1 * curl.a + 0.5 * wisp, 0.1, 2.0);

    // Fire stands in the mouth of the pipe: from behind the car this is the hot spot the rest streams from.
    let mouth = length(p) / in.nozzle.w;
    let bud = exp(-0.75 * mouth * mouth) * (0.35 + 0.65 * fuel);

    let fresh = 1.0 - smoothstep(0.05, 0.80, s);
    let heat = clamp(0.75 * body * (0.35 + 0.65 * fresh) * (0.5 + 0.5 * fuel) + 0.35 * thread * (0.3 + fresh), 0.0, 1.0);
    let cooled = clamp(smoothstep(0.08, 0.78, s + 0.20 * big.x) * 1.05 + 0.30 * sheet * flare - 0.50 * body, 0.0, 1.0);
    let hue = mix(in.root.rgb, in.tail.rgb, cooled);
    let white = smoothstep(0.40, 0.85, heat + 0.22 * (in.flow.z - 1.0)) * min(in.flow.z, 1.0);
    // The outermost gas is nearly spent and shows only the deep part of its colour.
    let spent = mix(in.tail.rgb * in.tail.rgb * 0.45, hue, smoothstep(0.02, 0.22, rich));
    var light = mix(spent, vec3<f32>(1.0), 0.46 * white) * (0.30 + 0.8 * heat + 2.2 * thread * (0.5 + 0.5 * fresh) + 1.5 * white * crease) * (0.45 + 0.75 * fuel) * (1.0 - 0.50 * cooled);
    light += mix(in.root.rgb, vec3<f32>(1.0), 0.30 * min(in.flow.z, 1.5)) * (2.6 * stream + 4.2 * bud);

    var wall = 1.0;
    if dot(in.plane.xyz, in.plane.xyz) > 0.0 {
        wall = smoothstep(0.0, 0.05, dot(in.plane.xyz, p) + in.plane.w);
    }
    // Old gas thins out, so the hot stream shows through it when seen from behind.
    let thin = mix(1.0, 0.14, smoothstep(0.12, 0.70, s));
    let density = ((0.34 * body + 0.36 * sheet) * thin + 0.95 * thread * mix(1.0, thin, 0.6) + 1.7 * stream + 1.3 * bud) * life * wall * in.span.z * (1.0 - smoothstep(0.55, 1.0, rim));
    return Gas(light, density);
}

fn fireball(in: VsOut, front: bool, srgb: bool) -> vec4<f32> {
    if front { discard; }
    let origin = globals.camera_pos.xyz - in.nozzle.xyz;
    let ray = in.world - globals.camera_pos.xyz;
    let direction = normalize(ray);
    let safe = select(vec3<f32>(1e-6), direction, abs(direction) > vec3<f32>(1e-6));
    let a = (in.low - origin) / safe;
    let b = (in.high - origin) / safe;
    let lo = min(a, b); let hi = max(a, b);
    let start = max(max(max(lo.x, lo.y), lo.z), 0.0);
    var end = min(min(hi.x, hi.y), hi.z);
    let pixel = vec2<i32>(in.clip.xy);
    let depth = textureLoad(scene_depth, pixel, 0);
    if depth > 0.0 {
        let size = vec2<f32>(textureDimensions(scene_depth));
        let ndc = vec2<f32>(in.clip.x / size.x * 2.0 - 1.0, 1.0 - in.clip.y / size.y * 2.0);
        let hit = view.inverse_view_proj * vec4<f32>(ndc, depth, 1.0);
        end = min(end, dot(hit.xyz / hit.w - globals.camera_pos.xyz, direction));
    }
    if end <= start { discard; }
    // Steps follow the size of the detail. Empty space around the gas is crossed in larger ones.
    let stride = in.control.w * 0.055;
    // The grain changes with every picture, so that temporal anti-aliasing averages it away.
    let shuffle = in.clip.xy + 5.588238 * floor(fract(in.flow.x * 7.0) * 64.0);
    let dither = fract(52.9829189 * fract(dot(shuffle, vec2<f32>(0.06711056, 0.00583715))));
    let optical = 13.0 * (0.2 / max(in.control.w, 0.05));
    var color = vec3<f32>(0.0);
    var through = 1.0;
    var seen = 1.0;
    var deepest = 0.0;
    var t = start + dither * stride;
    for (var i = 0u; i < 96u; i++) {
        if t >= end { break; }
        let gas = sample_gas(in, origin + direction * t);
        if gas.density <= 0.0 {
            t += stride * 1.8;
            continue;
        }
        let absorbed = 1.0 - exp(-gas.density * optical * stride);
        color += through * gas.light * absorbed;
        // Burning gas hides little of the fire behind it, so the core shines through.
        seen *= 1.0 - absorbed;
        through *= 1.0 - 0.45 * absorbed;
        deepest = t;
        if through < 0.03 { break; }
        t += stride;
    }
    let cover = 1.0 - seen;
    if cover <= 0.001 { discard; }

    let distance = length(ray);
    let fog = clamp((distance - globals.fog_range.x) / max(globals.fog_range.y - globals.fog_range.x, 0.001), 0.0, 1.0);
    let texel = in.clip.xy - view.region.xy;
    var bright = 0.0;
    var refracted = vec3<f32>(0.0);
    var bent = 0.0;
    if all(texel >= vec2<f32>(0.5)) && all(texel < view.region.zw) {
        // Look at the surroundings, not at one pixel: neither the grain of the road nor the edge of a shadow may print
        // through the gas.
        let height = f32(textureDimensions(scene_depth).y);
        var scene = vec3<f32>(0.0);
        for (var i = 0u; i < 20u; i++) {
            let turn = f32(i) * 2.39996;
            let offset = vec2<f32>(cos(turn), sin(turn)) * sqrt((f32(i) + 0.5) / 20.0) * height * 0.085;
            scene += textureLoad(backdrop, vec2<i32>(clamp(texel + offset, vec2<f32>(0.0), view.region.zw - 1.0)), 0).rgb;
        }
        bright = smoothstep(0.070, 0.62, dot(scene / 20.0, vec3<f32>(0.2126, 0.7152, 0.0722)));
        // Hot gas bends what is seen through its thin parts.
        let p = origin + direction * deepest;
        let wave = eddies(p * 1.9 + vec3<f32>(in.flow.y, 0.0, in.flow.y) - normalize(in.tip.xyz) * in.flow.x).xy;
        let moved = texel + clamp(wave * height * 0.0014, vec2<f32>(-3.0), vec2<f32>(3.0)) * min(in.span.w, 1.0);
        if all(moved >= vec2<f32>(0.5)) && all(moved <= view.region.zw - 0.5) {
            let neighbour = textureLoad(scene_depth, vec2<i32>(moved + view.region.xy), 0);
            bent = smoothstep(0.0, 0.25, cover) * (1.0 - smoothstep(0.0001, 0.001, max(neighbour - depth, 0.0)))
                * (1.0 - smoothstep(6.0, 22.0, distance));
            refracted = textureLoad(backdrop, vec2<i32>(moved), 0).rgb;
        }
    }
    color *= in.flow.w;
    // Roll the whole colour off together, so the hue survives over a sunlit road and the core still clips to white.
    let peak = max(color.r, max(color.g, color.b));
    let level = mix(1.04, 1.12, bright) * (1.0 - exp(-peak * mix(0.60, 1.25, bright)));
    color *= level / max(peak, 1e-6);
    let extinction = min(0.94, cover * min(1.0, level * mix(0.80, 1.25, bright)));
    if srgb {
        color = select(pow((color + 0.055) / 1.055, vec3<f32>(2.4)), color / 12.92, color <= vec3<f32>(0.04045));
    }
    let replaced = bent * (1.0 - extinction);
    return vec4<f32>(color + refracted * replaced, extinction + replaced) * (1.0 - fog);
}

@fragment fn fs_main(in: VsOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    return fireball(in, front, false);
}
@fragment fn fs_main_srgb(in: VsOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    return fireball(in, front, true);
}
