//! The engine: a cooled nozzle and chamber made of tubes, its injector and its mount.
//! Everything here is measured from the center of the nozzle exit, y up.

use alloc::vec;
use helio_math::{PI, cos, max, sin, tan};

use crate::mesh::{MaterialId, Mesh};
use crate::parts::dome;
use crate::sweep::Section;
use crate::vec::{Place, UP, V3, add, mix, scale, step, sub, unit};

/// The engine is also seen from arm's length, so its curves are drawn finer, m.
pub(crate) const CLOSE: f64 = 0.0012;

/// Outer dimensions of one engine, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineShape {
    pub throat_radius: f64,
    pub exit_radius: f64,
    pub chamber_radius: f64,
    pub chamber_length: f64,
    pub nozzle_length: f64,
}

/// The engine on the night stand.
impl Default for EngineShape {
    fn default() -> EngineShape {
        EngineShape { throat_radius: 0.120, exit_radius: 0.240, chamber_radius: 0.21, chamber_length: 0.45, nozzle_length: 0.46 }
    }
}

/// Length of the narrowing part between chamber and throat.
const NECK: f64 = 0.12;
const TUBES: u32 = 64;

impl EngineShape {
    /// Height of the chamber's top above the nozzle exit.
    pub fn top(&self) -> f64 {
        self.nozzle_length + NECK + self.chamber_length
    }

    /// Height of the plate that pushes against the stand.
    pub(crate) fn mount_top(&self) -> f64 {
        self.top() + 0.56
    }

    /// Radius of the gas side of the wall at height `y` above the exit.
    pub fn wall(&self, y: f64) -> f64 {
        let (throat, l) = (self.throat_radius, self.nozzle_length);
        let steep = tan(0.5);
        let round = 0.045;
        if y >= l + NECK {
            self.chamber_radius
        } else if y >= l {
            throat + (self.chamber_radius - throat) * 0.5 * (1.0 - cos((y - l) / NECK * PI))
        } else if y >= l - round {
            let d = (l - y) / round;
            throat + 0.5 * steep * round * d * d
        } else {
            // A cubic from the exit, where the wall is nearly straight, to the steep part under the throat.
            let h = l - round;
            let t = y / h;
            let (r0, r1) = (self.exit_radius, throat + 0.5 * steep * round);
            let (m0, m1) = (-tan(0.13) * h, -steep * h);
            let (t2, t3) = (t * t, t * t * t);
            r0 * (2.0 * t3 - 3.0 * t2 + 1.0) + m0 * (t3 - 2.0 * t2 + t) + r1 * (3.0 * t2 - 2.0 * t3) + m1 * (t3 - t2)
        }
    }

    /// Half the width of one cooling tube at height `y`.
    fn tube(&self, y: f64) -> f64 {
        PI * self.wall(y) / f64::from(TUBES)
    }

    /// Radius that clears the tubes from outside.
    pub fn skin(&self, y: f64) -> f64 {
        self.wall(y) + 2.0 * self.tube(y)
    }
}

pub fn engine(m: &mut Mesh, exit: V3, e: &EngineShape) {
    let mut part = Mesh::with_tolerance(crate::engine::CLOSE);
    tube_wall(&mut part, e, true);
    tube_wall(&mut part, e, false);
    lip(&mut part, e);
    bands(&mut part, e);
    injector(&mut part, e);
    mount(&mut part, e);
    igniter(&mut part, e);
    m.stamp(&part, &Place::new(exit), 100);
}

/// The wall of half-round tubes, seen from outside or from the hot side.
fn tube_wall(m: &mut Mesh, e: &EngineShape, outside: bool) {
    let skin = if outside { MaterialId::NickelAlloy.of(1) } else { MaterialId::ScorchedSteel.of(2) };
    let (rows, facets) = if outside { (38, 4) } else { (22, 2) };
    let top = e.top() - 0.01;
    let base = m.vertices.len() as u32;
    let columns = TUBES * (facets + 1);
    for j in 0..=rows {
        let y = 0.004 + (top - 0.004) * f64::from(j) / f64::from(rows);
        let (r, t) = (e.wall(y), e.tube(y));
        let slope = (e.wall(y + 0.002) - e.wall(y - 0.002)) / 0.004;
        for i in 0..TUBES {
            for k in 0..=facets {
                let a = PI * (f64::from(k) / f64::from(facets) - 0.5);
                let way = if outside { 1.0 } else { -1.0 };
                let around = (f64::from(i) + 0.5 + 0.5 * way * sin(a)) / f64::from(TUBES) * 2.0 * PI;
                let radial = [cos(around), 0.0, -sin(around)];
                let along = [-sin(around), 0.0, -cos(around)];
                let depth = r + t + way * t * cos(a);
                let normal = add(add(scale(radial, way * cos(a)), scale(along, way * sin(a))), [0.0, -slope * way * cos(a), 0.0]);
                m.vertex(step([0.0, y, 0.0], radial, depth), normal, [around * r, y], skin);
            }
        }
    }
    for j in 0..rows {
        for i in 0..TUBES {
            for k in 0..facets {
                let a = base + j * columns + i * (facets + 1) + k;
                m.indices.extend([a, a + 1, a + columns + 1, a, a + columns + 1, a + columns]);
            }
        }
    }
}

/// The ring that collects coolant at the exit, and the bottom edge of the wall.
fn lip(m: &mut Mesh, e: &EngineShape) {
    let r = e.exit_radius;
    let t = e.skin(0.0) - r;
    m.revolve([0.0; 3], UP, &[(0.004, r), (0.0, r + 0.002), (0.0, r + t), (0.012, r + t + 0.004), (0.024, r + t)], 64, MaterialId::NickelAlloy.of(3));
    m.ring([0.0, 0.045, 0.0], UP, r + t + 0.014, 0.021, 64, 14, MaterialId::NickelAlloy.of(4));
    // Short stubs join the ring to the wall.
    for i in 0..16 {
        let a = f64::from(i) / 16.0 * 2.0 * PI;
        let d = [cos(a), 0.0, -sin(a)];
        m.rod(step([0.0, 0.075, 0.0], d, r + t - 0.004), step([0.0, 0.05, 0.0], d, r + t + 0.02), 0.007, 8, MaterialId::NickelAlloy.of(5));
    }
}

/// Hoops that keep the tubes from bursting apart, each closed by a bolted lug.
fn bands(m: &mut Mesh, e: &EngineShape) {
    let l = e.nozzle_length;
    let top = e.top();
    let heights = [0.12, 0.19, 0.26, 0.33, l + 0.035, l + NECK - 0.01, l + NECK + 0.07, top - 0.06];
    for (i, y) in heights.into_iter().enumerate() {
        let seed = 10 + i as u32;
        let half = if i < 4 { 0.009 } else { 0.012 };
        let r = max(e.skin(y - half), e.skin(y + half)) - 0.001;
        let skin = MaterialId::BareSteel.of(seed);
        m.revolve([0.0, y, 0.0], UP, &[(-half, r - 0.01), (-half, r + 0.007), (half, r + 0.007), (half, r - 0.01)], 64, skin);
        let turned = 0.5 + 1.9 * i as f64;
        let out = [sin(turned), 0.0, cos(turned)];
        let place = Place::facing(step([0.0, y, 0.0], out, r + 0.02), out, UP);
        for s in [-1.0, 1.0] {
            m.block(&Place { at: place.point([s * 0.012, 0.0, 0.0]), ..place }, [0.004, half, 0.018], skin);
        }
        m.rod(place.point([-0.028, 0.0, 0.004]), place.point([0.028, 0.0, 0.004]), 0.004, 6, skin);
        m.bolt(place.point([0.016, 0.0, 0.004]), place.x, 0.011, skin);
    }
    // A plain sleeve around the chamber carries the serial number.
    let (y0, y1) = (l + NECK + 0.10, top - 0.085);
    let r = e.skin(top) + 0.004;
    let sleeve = MaterialId::BareSteel.of(30);
    m.revolve([0.0; 3], UP, &[(y0, r - 0.01), (y0, r), (y1, r), (y1, r - 0.01)], 72, sleeve);
    for y in [y0 + 0.012, y1 - 0.012] {
        m.ring([0.0, y, 0.0], UP, r, 0.003, 64, 6, sleeve);
        m.bolt_circle([0.0, y, 0.0], UP, r + 0.001, 24, 0.006, sleeve);
    }
    // Black stencil on a white patch, once toward each side that the cameras stand on.
    let middle = 0.5 * (y0 + y1);
    for (i, turned) in [0.6f64, -0.9].into_iter().enumerate() {
        let front = [sin(turned), 0.0, cos(turned)];
        let place = Place::facing([0.0, middle, 0.0], front, UP);
        let patch = r + 0.0012;
        m.sheet(24, 1, MaterialId::WhitePaint.of(33 + i as u32), |u, v| {
            let a = 0.74 * (2.0 * u - 1.0);
            place.point([patch * sin(a), 0.13 * v - 0.066, patch * cos(a)])
        });
        m.stencil_around([0.0, middle + 0.026, 0.0], front, patch, "SN 001", 0.054, MaterialId::Rubber.of(31));
        m.stencil_around([0.0, middle - 0.040, 0.0], front, patch, "LOX/ALC 93 KN", 0.022, MaterialId::Rubber.of(32));
    }
}

/// The bolted head: two thick flanges, the frosted oxygen dome, bosses for pressure lines.
fn injector(m: &mut Mesh, e: &EngineShape) {
    let top = e.top();
    let r = e.chamber_radius;
    let rim = r + 0.062;
    let steel = MaterialId::NickelAlloy.of(40);
    let cold = MaterialId::FrostedAluminum.of(41);
    // The face plate that closes the chamber, and the flange of the chamber below it.
    m.revolve([0.0, top - 0.012, 0.0], UP, &[(0.0, 0.0), (0.0, rim), (0.022, rim), (0.022, r * 0.8)], 64, steel);
    m.revolve([0.0, top + 0.013, 0.0], UP, &[(0.0, r * 0.8), (0.0, rim - 0.004), (0.028, rim - 0.004), (0.028, r * 0.95)], 64, MaterialId::Copper.of(42));
    m.revolve([0.0, top + 0.043, 0.0], UP, &[(0.0, r * 0.8), (0.0, rim), (0.024, rim), (0.024, r + 0.012), (0.030, r + 0.004)], 64, cold);
    let mut p = vec![(0.030, r + 0.004)];
    p.extend(dome(0.045, r - 0.004, 0.105, 10));
    m.revolve([0.0, top + 0.043, 0.0], UP, &p, 48, cold);
    let bolts = MaterialId::BareSteel.of(43);
    m.bolt_circle([0.0, top + 0.067, 0.0], UP, r + 0.037, 28, 0.021, bolts);
    m.bolt_circle([0.0, top - 0.012, 0.0], [0.0, -1.0, 0.0], r + 0.037, 28, 0.021, bolts);
    for i in 0..5 {
        let a = 0.9 + f64::from(i) * 1.13;
        let d = [sin(a), 0.0, cos(a)];
        let p = step([0.0, top + 0.027, 0.0], d, rim - 0.01);
        m.rod(p, step(p, d, 0.03), 0.009, 6, bolts);
        m.rod(step(p, d, 0.03), step(p, d, 0.045), 0.006, 8, MaterialId::Copper.of(44));
    }
}

/// From the dome upward: the gimbal, a load cell between two plates.
fn mount(m: &mut Mesh, e: &EngineShape) {
    let base = e.top() + 0.18;
    let steel = MaterialId::BareSteel.of(50);
    let paint = MaterialId::SafetyPaint.of(51);
    m.revolve([0.0, base, 0.0], UP, &[(0.0, 0.0), (0.0, 0.085), (0.022, 0.085), (0.022, 0.05), (0.03, 0.05)], 32, steel);
    m.bolt_circle([0.0, base + 0.022, 0.0], UP, 0.068, 8, 0.016, steel);
    let cross = base + 0.10;
    for s in [-1.0, 1.0] {
        m.cuboid([s * 0.045 - 0.011, base + 0.022, -0.036], [s * 0.045 + 0.011, cross + 0.03, 0.036], steel);
        m.cuboid([-0.036, cross - 0.03, s * 0.045 - 0.011], [0.036, base + 0.18, s * 0.045 + 0.011], steel);
    }
    m.rod([-0.075, cross, 0.0], [0.075, cross, 0.0], 0.016, 14, steel);
    m.rod([0.0, cross, -0.075], [0.0, cross, 0.075], 0.016, 14, steel);
    m.ball([0.0, cross, 0.0], 0.034, 16, steel);
    let plate = base + 0.18;
    let cell = [(0.0, 0.0), (0.0, 0.13), (0.026, 0.13), (0.026, 0.075), (0.04, 0.062), (0.155, 0.062), (0.17, 0.075), (0.17, 0.0)];
    m.revolve([0.0, plate, 0.0], UP, &cell, 36, paint);
    m.bolt_circle([0.0, plate + 0.026, 0.0], UP, 0.105, 10, 0.02, steel);
    m.junction_box([0.0, plate + 0.10, 0.075], [0.0, 0.0, 1.0], [0.05, 0.06, 0.03], MaterialId::BareSteel.of(52));
    let upper = plate + 0.17;
    m.revolve([0.0, upper, 0.0], UP, &[(0.0, 0.0), (0.0, 0.17), (0.03, 0.17), (0.03, 0.0)], 36, steel);
    m.bolt_circle([0.0, upper, 0.0], [0.0, -1.0, 0.0], 0.145, 12, 0.022, steel);
}

/// The spark lead: a plug in the head and a thick cable up to the deck.
fn igniter(m: &mut Mesh, e: &EngineShape) {
    let top = e.top();
    let front = [-0.35, 0.0, 0.94];
    let plug = step([0.0, top + 0.027, 0.0], front, e.chamber_radius + 0.055);
    m.rod(plug, step(plug, front, 0.05), 0.014, 6, MaterialId::BareSteel.of(60));
    m.rod(step(plug, front, 0.05), step(plug, front, 0.10), 0.011, 10, MaterialId::WhitePaint.of(61));
    let end = step(plug, front, 0.10);
    let lead =
        crate::sweep::bend(&[end, step(end, front, 0.09), add(end, [-0.28, -0.10, -0.02]), [-0.62, top + 0.05, -0.12], [-0.60, top + 0.86, -0.32]], 0.12, 6);
    m.tube(&lead, 0.008, 8, MaterialId::Copper.of(62));
}

/// Stiff arms that hold the swinging engine still during a test. Each anchor hangs from a girder
/// whose underside is at height `under`.
pub fn stiff_arms(m: &mut Mesh, exit: V3, e: &EngineShape, anchors: [V3; 2], under: f64) {
    let y = exit[1] + e.nozzle_length + NECK + 0.07;
    let steel = MaterialId::BareSteel.of(70);
    for (i, anchor) in anchors.into_iter().enumerate() {
        let d = unit([anchor[0] - exit[0], 0.0, anchor[2] - exit[2]]);
        let near = step([exit[0], y, exit[2]], d, e.skin(e.top()) + 0.012);
        let joint = step(near, d, 0.07);
        m.beam(near, joint, Section::Tube(0.05, 0.03), UP, steel);
        m.rod([joint[0], joint[1] - 0.035, joint[2]], [joint[0], joint[1] + 0.035, joint[2]], 0.012, 10, steel);
        m.tube(&[joint, anchor], 0.019, 12, MaterialId::SafetyPaint.of(71 + i as u32));
        for t in [0.12, 0.88] {
            let p = mix(joint, anchor, t);
            m.rod(step(p, unit(sub(anchor, joint)), -0.04), step(p, unit(sub(anchor, joint)), 0.04), 0.027, 6, steel);
        }
        m.rod([anchor[0], anchor[1] - 0.05, anchor[2]], [anchor[0], anchor[1] + 0.05, anchor[2]], 0.016, 10, steel);
        let hanger = MaterialId::Primer.of(75 + i as u32);
        let back = |y: f64, z: f64| [anchor[0], y, anchor[2] - z];
        m.beam(back(under, 0.09), back(anchor[1] - 0.2, 0.09), Section::Wide(0.16, 0.14), [0.0, 0.0, 1.0], hanger);
        m.beam(back(anchor[1] + 0.05, 0.17), back(under, 0.62), Section::Angle(0.07, 0.07), UP, hanger);
    }
}
