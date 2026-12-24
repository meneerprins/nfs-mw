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
};

@vertex
fn vs_main(@builtin(vertex_index) index: u32,
    @location(0) m0: vec4<f32>, @location(1) m1: vec4<f32>,
    @location(2) m2: vec4<f32>, @location(3) m3: vec4<f32>,
    @location(4) nozzle: vec4<f32>, @location(5) control: vec4<f32>,
    @location(6) tip: vec4<f32>, @location(7) span: vec4<f32>, @location(8) flow: vec4<f32>,
    @location(12) root: vec4<f32>, @location(13) tail: vec4<f32>, @location(14) plane: vec4<f32>) -> VsOut {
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
    out.root = root; out.tail = tail; out.plane = plane;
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
    let away = p - (2.0 * control * s + bow * s * s);
    let behind = dot(p, normalize(control));
    if s <= 0.0 && behind < -0.004 { return NOTHING; }

    let time = in.flow.x;
    let seed = in.flow.y;
    let length = in.tip.w;
    let rough = in.span.w;
    // Opens quickly out of the pipe, stays fat, and rounds off at the end.
    let open = smoothstep(0.0, 0.36, s);
    let widest = in.control.w;
    var radius = mix(in.nozzle.w, widest, open * (2.0 - open) * (1.0 - 0.30 * smoothstep(0.62, 1.0, s)));
    let reach = radius * (1.0 + 0.62 * open);
    if dot(away, away) > reach * reach { return NOTHING; }

    // A frame that turns with the path, so the gas is carried round the bend instead of through it.
    let side = normalize(cross(tangent, vec3<f32>(0.0, 0.13, 1.0)));
    let up = cross(side, tangent);
    let q = vec3<f32>(dot(away, side), dot(away, up), s * length + min(behind, 0.0));
    let drift = vec3<f32>(seed * 0.37, seed * 0.61, seed * 0.83 - time);
    // Large eddies travel a little slower than the detail they carry, so the shape keeps changing while it moves.
    let big = eddies(q * vec3<f32>(1.35, 1.35, 1.0) + drift * vec3<f32>(1.0, 1.0, 0.78));
    let torn = rough * smoothstep(0.015, 0.45, s);
    let at = q * vec3<f32>(2.5, 2.5, 1.7) + big.xyz * 0.17 + drift * vec3<f32>(1.0, 1.0, 1.32) + 0.41;
    let fine = eddies(at).a + 0.5 * eddies(at * 2.03 + big.zxy * 0.12).a;

    // Pulses of combustion ride down the plume: fat and thin places, never a smooth cone.
    let beat = eddies(vec3<f32>(seed * 0.11, 0.35, (s * length - time * 1.1) * 0.8)).r;
    radius *= 1.0 + 0.34 * torn * beat;
    let sway = (side * big.x + up * big.y) * radius * 0.62 * torn;
    let r = distance(away, sway) / radius;

    // How far along the gas has come since ignition, and how far it has left the pipe after the last of it.
    let ragged = 0.16 * fine;
    let arrived = 1.0 - smoothstep(in.span.x - 0.22, in.span.x + 0.02, s + ragged);
    let left = smoothstep(in.span.y - 0.03, in.span.y + 0.24, s + ragged);
    let life = arrived * left;
    if life <= 0.0 { return NOTHING; }

    let burnt = smoothstep(0.34, 1.0, s);
    let body = 1.0 - r + torn * (0.50 * big.z + 0.62 * fine) - 0.62 * burnt;
    let mass = smoothstep(0.0, 0.52, body);
    if mass <= 0.0 { return NOTHING; }

    // Heat is highest where fresh mixture burns: inside, near the pipe and in the folds.
    let heat = clamp(body * 0.92 + 0.10 * (1.0 - open) - 0.42 * burnt + 0.10 * beat, 0.0, 1.0);
    let cooled = clamp(smoothstep(0.12, 0.74, s + 0.10 * big.x) * 0.92 + 0.42 * smoothstep(0.45, 1.05, r) - 0.12, 0.0, 1.0);
    let hue = mix(in.root.rgb, in.tail.rgb, cooled);
    let white = smoothstep(0.58, 1.02, heat + 0.22 * (in.flow.z - 1.0)) * min(in.flow.z, 1.0);
    var light = mix(hue, vec3<f32>(1.0), 0.72 * white) * (0.42 + 1.25 * heat + 1.9 * white);
    // The last thin gas keeps only the deeper part of the outer colour.
    let ember = in.tail.rgb * in.tail.rgb;
    light = mix(light, ember * 0.60, 0.55 * (1.0 - smoothstep(0.05, 0.42, heat)));
    // A hard blue-white bud sits in the mouth of the pipe.
    let bud = (1.0 - smoothstep(0.0, 0.10, s)) * (1.0 - smoothstep(0.30, 1.20, r));
    light += mix(in.root.rgb, vec3<f32>(1.0), 0.35 * min(in.flow.z, 1.5)) * 1.5 * bud;

    var wall = 1.0;
    if dot(in.plane.xyz, in.plane.xyz) > 0.0 {
        wall = smoothstep(0.0, 0.05, dot(in.plane.xyz, p) + in.plane.w);
    }
    let density = (mass * (0.24 + 0.76 * heat) + bud) * life * wall * in.span.z;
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
    // Steps follow the size of the detail, not the size of the box, so a long look down the plume stays sharp.
    let steps = u32(clamp((end - start) / (in.control.w * 0.10), 14.0, 48.0));
    let stride = (end - start) / f32(steps);
    let dither = fract(52.9829189 * fract(dot(in.clip.xy, vec2<f32>(0.06711056, 0.00583715))));
    let optical = stride * 13.0 * (0.2 / max(in.control.w, 0.05));
    var color = vec3<f32>(0.0);
    var through = 1.0;
    var deepest = 0.0;
    for (var i = 0u; i < steps; i++) {
        let t = start + (f32(i) + 0.35 + 0.3 * dither) * stride;
        let gas = sample_gas(in, origin + direction * t);
        if gas.density <= 0.0 { continue; }
        let absorbed = 1.0 - exp(-gas.density * optical);
        color += through * gas.light * absorbed;
        through *= 1.0 - absorbed;
        deepest = t;
        if through < 0.015 { break; }
    }
    let cover = 1.0 - through;
    if cover <= 0.001 { discard; }

    let distance = length(ray);
    let fog = clamp((distance - globals.fog_range.x) / max(globals.fog_range.y - globals.fog_range.x, 0.001), 0.0, 1.0);
    let texel = in.clip.xy - view.region.xy;
    var bright = 0.0;
    var refracted = vec3<f32>(0.0);
    var bent = 0.0;
    if all(texel >= vec2<f32>(0.5)) && all(texel < view.region.zw) {
        // Look at the surroundings, not at one pixel: the grain of the road must not print through the gas.
        let height = f32(textureDimensions(scene_depth).y);
        var scene = vec3<f32>(0.0);
        for (var i = 0u; i < 12u; i++) {
            let turn = f32(i) * 2.39996;
            let offset = vec2<f32>(cos(turn), sin(turn)) * sqrt((f32(i) + 0.5) / 12.0) * height * 0.022;
            scene += textureLoad(backdrop, vec2<i32>(clamp(texel + offset, vec2<f32>(0.0), view.region.zw - 1.0)), 0).rgb;
        }
        bright = smoothstep(0.070, 0.62, dot(scene / 12.0, vec3<f32>(0.2126, 0.7152, 0.0722)));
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
    let level = 1.12 * (1.0 - exp(-peak * mix(1.05, 1.45, bright)));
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
