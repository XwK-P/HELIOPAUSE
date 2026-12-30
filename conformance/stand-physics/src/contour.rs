//! The wall of a chamber and its nozzle by the words of PRP-M4, for sums along it.

/// The angles where the arc behind the throat ends and at the exit, in degrees, by the area ratio.
const ANGLES: [(f64, f64, f64); 6] = [(4.0, 25.0, 14.0), (10.0, 29.0, 11.0), (20.0, 31.0, 9.0), (40.0, 33.0, 8.0), (80.0, 34.0, 7.0), (200.0, 35.0, 6.0)];

/// Points along the wall: place behind the throat and radius, m, from the injector to the exit.
pub fn contour(throat_diameter: f64, area_ratio: f64, contraction: f64, characteristic_length: f64, bell: f64) -> Vec<(f64, f64)> {
    let throat = throat_diameter / 2.0;
    let (chamber, exit) = (throat * contraction.sqrt(), throat * area_ratio.sqrt());
    let cone = (chamber - throat) / 30f64.to_radians().tan();
    let pi = std::f64::consts::PI;
    let in_cone = pi * cone / 3.0 * (chamber * chamber + chamber * throat + throat * throat);
    // not a limit: a short chamber has no cylinder, only the cone
    let cylinder = f64::max(0.0, (characteristic_length * pi * throat * throat - in_cone) / (pi * chamber * chamber));
    let (start, end) = angles(area_ratio);
    let length = bell * (exit - throat) / 15f64.to_radians().tan();
    let arc = 0.382 * throat;
    let (nx, nr) = (arc * start.sin(), throat + arc * (1.0 - start.cos()));
    // Where the tangents of both ends cross.
    let (below, above) = (nr - start.tan() * nx, exit - end.tan() * length);
    let mut qx = (above - below) / (start.tan() - end.tan());
    let mut qr = start.tan() * qx + below;
    // not a limit: tangents that don't cross between the ends make a straight line
    if qx <= nx || qx >= length {
        (qx, qr) = (f64::midpoint(nx, length), f64::midpoint(nr, exit));
    }
    let parts = 400;
    let mut wall = vec![(-cone - cylinder, chamber), (-cone, chamber), (0.0, throat)];
    wall.extend((1..=20).map(|k| {
        let angle = start * f64::from(k) / 20.0;
        (arc * angle.sin(), throat + arc * (1.0 - angle.cos()))
    }));
    wall.extend((1..=parts).map(|k| {
        let t = f64::from(k) / f64::from(parts);
        let along = |n: f64, q: f64, e: f64| (1.0 - t).powi(2) * n + 2.0 * t * (1.0 - t) * q + t * t * e;
        (along(nx, qx, length), along(nr, qr, exit))
    }));
    wall
}

fn angles(area_ratio: f64) -> (f64, f64) {
    let place = area_ratio.ln();
    let radians = |start: f64, end: f64| (start.to_radians(), end.to_radians());
    for two in ANGLES.windows(2) {
        let ((e0, s0, x0), (e1, s1, x1)) = (two[0], two[1]);
        // not a limit: finds the stretch of the table
        if area_ratio <= e1 {
            // not a limit: the first line of the table holds before it
            let part = f64::max(0.0, (place - e0.ln()) / (e1.ln() - e0.ln()));
            return radians(s0 + (s1 - s0) * part, x0 + (x1 - x0) * part);
        }
    }
    radians(ANGLES[5].1, ANGLES[5].2)
}

/// Sums a quantity of the radius along the wall, m.
pub fn along(wall: &[(f64, f64)], value: impl Fn(f64) -> f64) -> f64 {
    let mut sum = 0.0;
    for two in wall.windows(2) {
        let ((x0, r0), (x1, r1)) = (two[0], two[1]);
        let parts = 40;
        let step = (x1 - x0).hypot(r1 - r0) / f64::from(parts);
        for k in 0..parts {
            sum += step * value(r0 + (r1 - r0) * (f64::from(k) + 0.5) / f64::from(parts));
        }
    }
    sum
}
