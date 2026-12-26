// The night sky, candela per square meter.
//!include noise

// Stars by brightness as the real sky has them: about 9,000 down to magnitude 6.5, and five times
// as many for every magnitude and a half fainter. Places are random.
const STAR_FAINTEST: f32 = 6.4e-9;      // lux from a star of magnitude 6.5
const STAR_CELLS: f32 = 80.0;           // cells across half a face of the cube around the camera
const STAR_SHARE: f32 = 0.059;          // cells that hold a star

fn stars(dir: vec3f) -> vec3f {
    let a = abs(dir);
    let m = max(a.x, max(a.y, a.z));
    let q = dir / m * STAR_CELLS;
    let cell = vec3i(floor(q + 0.5));
    if hash3(cell) > STAR_SHARE { return vec3f(0.0); }
    let offset = (vec3f(hash3(cell + 77), hash3(cell + 131), hash3(cell + 211)) - 0.5) * 0.6;
    let miss = dir - normalize(vec3f(cell) + offset);
    // A point of light spreads over at least a pixel.
    let blur = max(frame.pixel_angle * 0.62, 1.5e-4);
    let spread = dot(miss, miss) / (2.0 * blur * blur);
    if spread > 12.0 { return vec3f(0.0); }
    let light = min(STAR_FAINTEST * pow(hash3(cell + 31) + 1e-4, -0.83), 4e-6);
    let warm = hash3(cell + 57);
    let tint = mix(vec3f(1.25, 0.96, 0.70), vec3f(0.80, 1.0, 1.35), warm);
    return tint * light * exp(-spread) / (2.0 * PI * blur * blur);
}

fn milky_way(dir: vec3f) -> vec3f {
    let off = dot(dir, normalize(vec3f(0.62, 0.38, -0.68)));
    let band = exp(-off * off * 34.0);
    if band < 0.02 { return vec3f(0.0); }
    let cloud = fbm3(dir * 6.0 + 3.0, 4);
    let rift = smoothstep(0.42, 0.62, fbm3(dir * vec3f(9.0, 9.0, 9.0) + 20.0, 4)) * exp(-off * off * 260.0);
    return vec3f(0.95, 0.96, 1.0) * 9e-4 * band * (0.3 + 1.2 * cloud) * (1.0 - 0.75 * rift);
}

fn sky_luminance(dir: vec3f) -> vec3f {
    let up = max(dir.y, 0.0);
    // Air glows faintly everywhere, more along the long path near the horizon.
    var c = vec3f(0.00017, 0.00021, 0.00024) * (1.0 + 2.6 * exp(-up * 7.0));
    if dir.y <= 0.0 { return c * frame.night; }
    if frame.exposure > 0.0025 {
        let clear = 1.0 - exp(-up * 9.0);
        c += stars(dir) * clear;
        if frame.exposure > 0.125 { c += milky_way(dir) * clear; }
    }
    return c * frame.night;
}
