use super::*;

#[test]
fn bend_projection_uses_car_to_apex_and_cursor_to_apex_vectors() {
    for sign in [-1.0, 1.0] {
        let car = Vec2::ZERO;
        let apex = Vec2::new(0.0, 10.0);
        let cursor = Vec2::new(sign * 10.0, 20.0);
        let body = Body {
            position: Vec3::ZERO,
            velocity: Vec3::Z * 60.0,
            forward: Vec2::Y,
            half_width: 1.0,
            half_length: 2.0,
        };
        let cookie = Cookie::new(Vec3::ZERO, Vec2::new(-10.0, 0.0), Vec2::new(10.0, 0.0), 0.0, 0);
        let occlusion = Occlusion {
            current: cookie,
            current_index: 0,
            out_of_bounds: 0.0,
            road: sign as i8,
            avoidable: 0,
            from_behind: false,
            apex: Vec3::new(0.0, 0.0, 10.0),
            apex_width: 20.0,
            position: Vec3::ZERO,
            trail_speed: 0.0,
            closing_speed: 0.0,
        };
        let result = aim_point(car, apex, cursor, &occlusion, &body);
        let expected = Vec3::new(-sign * 3.535_534, 0.0, 11.464_466);
        assert!(result.distance(expected) < 1e-4, "{result:?} != {expected:?}");
    }
}

fn section(z: f32, left: f32, right: f32) -> Cookie {
    Cookie::new(Vec3::new((left + right) * 0.5, 0.0, z), Vec2::new(left, z), Vec2::new(right, z), 0.0, 0)
}

#[test]
fn visible_cursor_clears_an_intermediate_centre_outside_the_limits() {
    let sections = [section(3.0, -1.0, 1.0), section(6.0, -1.0, 8.0)];
    assert_eq!(sweep(&sections, Vec2::ZERO, Vec3::Z * 10.0), None);
}

#[test]
fn crossing_limits_stop_before_a_cursor_on_the_opposite_side() {
    let sections = [section(3.0, -1.0, 1.0), section(6.0, 4.0, 8.0)];
    let result = sweep(&sections, Vec2::ZERO, Vec3::new(-8.0, 0.0, 12.0));
    assert_eq!(result, Some((1, Vec2::new(1.0, 3.0), 0)));
}

#[test]
fn obstruction_uses_the_limiting_section_height_and_the_speed_toward_the_target() {
    let mut trail = Trail::default();
    let mut first = section(3.0, -1.0, 1.0);
    first.centre.y = 5.0;
    trail.record(first, 0.0);
    trail.record(section(6.0, 4.0, 8.0), 0.0);
    let me =
        Body { position: Vec3::ZERO, velocity: Vec3::X * 5.0, forward: Vec2::Y, half_width: 0.9, half_length: 2.0 };
    let o =
        update_occluded_position(&trail, &me, Vec3::new(7.0, 8.0, 9.0), Vec3::Z, [] as [Body; 0], false, 0.9).unwrap();
    assert_eq!(o.apex.y, 5.0);
    assert_eq!(o.position.y, 5.0);
    assert!((o.speed_along_aim(&me) - 5.0 * xz(o.position).normalize().x).abs() < 1e-5);
}
