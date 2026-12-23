use crate::{Renderer, gpu::test_support};
use blackbox_gfx::*;
use blackbox_gfx_testkit::mesh::{MeshBuilder, prelit};
use glam::{Mat4, Vec3};

const SIZE: (u32, u32) = (320, 240);

fn half_float(bits: u16) -> f32 {
    let (exponent, fraction) = (i32::from((bits >> 10) & 31), f32::from(bits & 1023));
    let size = match exponent {
        0 => fraction * 2f32.powi(-24),
        _ => (1.0 + fraction / 1024.0) * 2f32.powi(exponent - 15),
    };
    match bits >> 15 {
        0 => size,
        _ => -size,
    }
}

/// The mean bounce factor of the 21-by-21 pixels around the image centre.
fn centre(r: &Renderer) -> Vec3 {
    let output = &r.bounce.as_ref().expect("bounce light").images.output;
    let bytes = r.read_raw_texture(output.texture(), SIZE, 8).expect("bounce image");
    let pixel = |x: u32, y: u32| {
        let at = ((y * SIZE.0 + x) * 8) as usize;
        let channel = |c: usize| half_float(u16::from_le_bytes([bytes[at + c * 2], bytes[at + c * 2 + 1]]));
        Vec3::new(channel(0), channel(1), channel(2))
    };
    let around = |middle: u32| middle - 10..=middle + 10;
    let all: Vec<_> = around(SIZE.1 / 2).flat_map(|y| around(SIZE.0 / 2).map(move |x| (x, y))).collect();
    all.iter().map(|&(x, y)| pixel(x, y)).sum::<Vec3>() / all.len() as f32
}

fn quad(r: &mut Renderer, corners: [Vec3; 4], colour: [f32; 3]) -> Instance {
    let mut mesh = MeshBuilder::new();
    mesh.state(None, BlendMode::Opaque, Shading::Prelit);
    mesh.flat_quad(corners, prelit(colour, 1.0));
    Instance::new(mesh.finish().upload(r, "bounce light surface"), Mat4::IDENTITY)
}

fn level(size: f32, height: f32) -> [Vec3; 4] {
    [(-size, -size), (size, -size), (size, size), (-size, size)].map(|(x, y)| Vec3::new(x, y, height))
}

#[test]
#[ignore = "requires Vulkan RT and BLACKBOX_RT_REFLECTIONS=1"]
fn a_roof_darkens_the_ground_below_it_and_a_red_wall_tints_it() {
    if std::env::var("BLACKBOX_RT_REFLECTIONS").as_deref() != Ok("1")
        || test_support::test_api() != crate::Backend::Vulkan
    {
        return;
    }
    let _gpu = test_support::serial();
    let mut r = Renderer::headless(SIZE, test_support::options()).expect("Vulkan RT renderer");
    let ground = quad(&mut r, level(40.0, 0.0), [0.2; 3]);
    let roof = quad(&mut r, level(4.0, 2.5), [0.05; 3]);
    let wall = [(3.0, 0.0), (-3.0, 0.0), (-3.0, 6.0), (3.0, 6.0)].map(|(x, z)| Vec3::new(x, 1.0, z));
    let wall = quad(&mut r, wall, [0.9, 0.1, 0.1]);
    let eye = Vec3::new(0.0, -9.0, 1.5);
    let frame = FrameParams {
        view: glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Z),
        projection: Projection::PerspectiveInfiniteReverse { fov_y: 0.3, aspect: 320.0 / 240.0, near: 0.1 },
        camera_position: eye,
        light_dir: Vec3::NEG_Z,
        clear_color: [0.0; 3],
        fog: None,
        scattering: None,
        surface_light: None,
        camera_cut: false,
        shadow_tuning: None,
    };
    let options = RenderExperiments {
        bounce_light: true,
        bounce_light_strength: 1.0,
        bounce_light_floor: 0.0,
        ..Default::default()
    };
    r.set_render_experiments(options);
    let draw = |r: &mut Renderer, instances: &[Instance]| {
        r.capture(SIZE.0, SIZE.1, &frame, instances).expect("capture");
        centre(r)
    };
    let open = draw(&mut r, &[ground]);
    assert!(open.min_element() > 1.0 && open.max_element() < 1.2, "open ground gains a little: {open}");
    let covered = draw(&mut r, &[ground, roof]);
    assert!(covered.max_element() < 0.8 * open.min_element(), "a low roof takes most of the sky: {covered}");
    let beside = draw(&mut r, &[ground, wall]);
    assert!(beside.x > beside.y * 1.1, "the red wall tints the ground: {beside}");
    r.set_render_experiments(RenderExperiments::default());
    r.capture(SIZE.0, SIZE.1, &frame, &[ground]).expect("capture");
    assert!(r.bounce.is_none(), "switched off it frees its images");
    assert_eq!(r.shared.shadows.bounce.texture().width(), 1);
}
