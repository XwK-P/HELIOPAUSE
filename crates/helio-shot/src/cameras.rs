//! Fixed views for pictures and checks.

use glam::DVec3;
use helio_render::Camera;

pub fn named(name: &str) -> Camera {
    let view = |position: [f64; 3], target: [f64; 3], fov_degrees: f32| Camera {
        position: DVec3::from_array(position), target: DVec3::from_array(target),
        fov: fov_degrees.to_radians(),
    };
    // Judged positions (docs/direction, night engine firing): distance, angle off the exhaust, height.
    let around = |distance: f64, degrees: f64, height: f64, target: [f64; 3], fov: f32| {
        let a = degrees.to_radians();
        view([distance * a.cos(), height, distance * a.sin()], target, fov)
    };
    match name {
        "A" => around(60.0, 60.0, 2.4, [7.0, 7.0, 0.0], 26.0),
        "A-tight" => around(60.0, 60.0, 2.4, [2.0, 4.4, 0.0], 10.0),
        "B" => around(150.0, 120.0, 2.0, [6.0, 8.0, 0.0], 14.0),
        "C" => around(1000.0, 75.0, 12.0, [30.0, 28.0, 0.0], 10.0),
        "hero" => view([-15.0, 1.7, 30.0], [2.5, 6.6, 0.0], 34.0),
        "close" => view([-4.5, 4.2, 9.0], [0.2, 5.0, 0.0], 38.0),
        "wide" => view([-30.0, 2.0, 52.0], [6.0, 8.0, 0.0], 40.0),
        "downstream" => view([34.0, 2.2, 14.0], [2.0, 6.0, 0.0], 36.0),
        "bunker" => view([-75.0, 2.5, 130.0], [4.0, 9.0, 0.0], 20.0),
        // The art direction's positions: A at 60 m with two lenses, C at 1,000 m.
        "a10" => view([30.0, 1.8, 52.0], [0.6, 4.6, 0.0], 10.0),
        "a26" => view([30.0, 1.8, 52.0], [4.0, 8.2, 0.0], 26.0),
        "c10" => view([259.0, 10.0, 966.0], [0.0, 12.0, 0.0], 10.0),
        "engine" => view([-1.6, 6.2, 2.6], [0.05, 7.15, -0.1], 38.0),
        "engine_right" => view([1.9, 7.6, 2.2], [0.1, 7.05, -0.3], 42.0),
        "pit" => view([-5.0, 2.6, 7.0], [1.2, 1.2, 0.0], 45.0),
        "deck" => view([-9.0, 11.5, 11.0], [0.0, 11.0, -1.5], 45.0),
        "tank" => view([-3.6, 11.4, 2.6], [-0.9, 11.1, -1.6], 42.0),
        "top" => view([-14.0, 3.0, 24.0], [-0.5, 16.6, -3.0], 20.0),
        "ground" => view([-6.0, 1.6, 15.0], [3.0, 0.0, 4.0], 45.0),
        "back" => view([16.0, 5.0, -26.0], [0.0, 7.0, -3.0], 45.0),
        "high" => view([-38.0, 26.0, 48.0], [2.0, 3.0, -4.0], 45.0),
        "look_bunker" => view([-50.0, 3.5, 92.0], [-75.0, 2.4, 130.0], 40.0),
        "far" => view([-500.0, 6.0, 866.0], [4.0, 14.0, 0.0], 8.0),
        // Position A of the direction sheet: 60 m from the nozzle, 60 degrees off the exhaust's direction.
        "a" => view([30.0, 2.2, 52.0], [7.0, 9.5, 0.0], 26.0),
        "a-tight" => view([30.0, 2.2, 52.0], [2.5, 4.6, 0.0], 10.0),
        // Position C: 1,000 m away, 75 degrees off.
        "c" => view([258.8, 12.0, 965.9], [34.0, 38.0, 0.0], 10.0),
        _ => panic!("no camera named {name}"),
    }
}
