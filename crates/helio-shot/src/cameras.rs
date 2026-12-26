//! Fixed views for pictures and checks.

use glam::DVec3;
use helio_render::Camera;

pub fn named(name: &str) -> Camera {
    let view = |position: [f64; 3], target: [f64; 3], fov_degrees: f32| Camera {
        position: DVec3::from_array(position), target: DVec3::from_array(target),
        fov: fov_degrees.to_radians(), exposure_bias: 0.0,
    };
    match name {
        "hero" => view([-15.0, 1.7, 30.0], [2.5, 6.6, 0.0], 34.0),
        "close" => view([-4.5, 4.2, 9.0], [0.2, 5.0, 0.0], 38.0),
        "wide" => view([-30.0, 2.0, 52.0], [6.0, 8.0, 0.0], 40.0),
        "downstream" => view([34.0, 2.2, 14.0], [2.0, 6.0, 0.0], 36.0),
        "bunker" => view([-75.0, 2.5, 130.0], [4.0, 9.0, 0.0], 20.0),
        "far" => view([-500.0, 6.0, 866.0], [4.0, 14.0, 0.0], 8.0),
        // Position A of the direction sheet: 60 m from the nozzle, 60 degrees off the exhaust's direction.
        "a" => view([30.0, 2.2, 52.0], [7.0, 9.5, 0.0], 26.0),
        "a-tight" => view([30.0, 2.2, 52.0], [2.5, 4.6, 0.0], 10.0),
        // Position C: 1,000 m away, 75 degrees off.
        "c" => view([258.8, 12.0, 965.9], [34.0, 38.0, 0.0], 10.0),
        _ => panic!("no camera named {name}"),
    }
}
