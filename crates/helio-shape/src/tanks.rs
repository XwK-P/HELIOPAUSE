//! Oxygen and alcohol tanks on the engine deck, and the pipes between them and the engine.

use helio_math::{PI, cos, sin};

use crate::feed::{ALCOHOL_IN, OXYGEN_IN};
use crate::layout::StandLayout;
use crate::mesh::{MaterialId, Mesh, Skin};
use crate::parts::vessel;
use crate::sweep::Section;
use crate::vec::{Place, UP, V3, add, step};

struct Tank {
    foot: V3,
    radius: f64,
    barrel: f64,
    bulge: f64,
    skin: Skin,
}

pub fn tanks(m: &mut Mesh, l: &StandLayout) {
    let oxygen = Tank { foot: [-1.25, l.deck + 1.25, -1.35], radius: 1.05, barrel: 3.5, bulge: 0.42, skin: MaterialId::FrostedAluminum.of(300) };
    let alcohol = Tank { foot: [1.75, l.deck + 1.15, -1.75], radius: 0.86, barrel: 2.7, bulge: 0.34, skin: MaterialId::WhitePaint.of(301) };
    let front = [0.12, 0.0, 1.0];
    shell(m, &oxygen);
    shell(m, &alcohol);
    m.stencil_around(step(oxygen.foot, UP, 2.35), front, oxygen.radius, "LIQUID", 0.30, MaterialId::Rubber.of(302));
    m.stencil_around(step(oxygen.foot, UP, 1.90), front, oxygen.radius, "OXYGEN", 0.30, MaterialId::Rubber.of(303));
    m.stencil_around(step(alcohol.foot, UP, 1.75), front, alcohol.radius, "ALCOHOL", 0.22, MaterialId::Rubber.of(304));
    m.stencil_around(step(alcohol.foot, UP, 1.42), front, alcohol.radius, "75%", 0.22, MaterialId::Rubber.of(305));
    outlets(m, l, &oxygen, &alcohol);
    tops(m, l, &oxygen, &alcohol);
    sight_glass(m, &alcohol);
}

/// Barrel, domes, weld seams, a skirt of legs and a ring of lifting eyes.
fn shell(m: &mut Mesh, t: &Tank) {
    m.revolve(t.foot, UP, &vessel(t.barrel, t.radius, t.bulge, 10), 72, t.skin);
    let rings = (t.barrel / 0.9) as u32;
    for i in 0..=rings {
        let y = t.barrel * f64::from(i) / f64::from(rings);
        m.ring(step(t.foot, UP, y), UP, t.radius, 0.007, 72, 6, t.skin);
        let a = 0.7 + 2.1 * f64::from(i);
        if i < rings {
            let d = [cos(a) * t.radius, 0.0, sin(a) * t.radius];
            let p = add(t.foot, d);
            m.weld(step(p, UP, y), step(p, UP, y + t.barrel / f64::from(rings)), 0.006, 310 + i);
        }
    }
    let steel = MaterialId::PaintedSteel.of(320);
    let deck = t.foot[1] - t.bulge - 0.62;
    m.revolve(step(t.foot, UP, -0.05), UP, &[(0.0, t.radius), (0.0, t.radius + 0.07), (0.02, t.radius + 0.07), (0.02, t.radius)], 48, steel);
    for i in 0..6 {
        let a = PI * (f64::from(i) / 3.0 + 1.0 / 6.0);
        let d = [cos(a), 0.0, sin(a)];
        let at = |r: f64, y: f64| [t.foot[0] + d[0] * r, y, t.foot[2] + d[2] * r];
        m.beam(at(t.radius + 0.045, deck), at(t.radius + 0.045, t.foot[1] + 0.35), Section::Wide(0.12, 0.10), d, steel);
        m.base_plate(at(t.radius + 0.045, deck), 0.10, steel);
        let next = PI * (f64::from(i) / 3.0 + 0.5);
        let e = [cos(next), 0.0, sin(next)];
        m.rod(at(t.radius + 0.045, deck + 0.08), [t.foot[0] + e[0] * (t.radius + 0.045), t.foot[1], t.foot[2] + e[2] * (t.radius + 0.045)], 0.016, 8, steel);
        let eye = at(t.radius * 0.72, t.foot[1] + t.barrel + t.bulge * 0.69);
        m.ring(step(eye, UP, 0.05), d, 0.05, 0.012, 16, 6, steel);
    }
}

/// From the bottom of each tank down through the deck to the engine.
fn outlets(m: &mut Mesh, l: &StandLayout, oxygen: &Tank, alcohol: &Tank) {
    let exit = l.nozzle_exit;
    let red = MaterialId::FadedRed.of(330);
    for (t, inlet, skin) in [(oxygen, OXYGEN_IN, oxygen.skin), (alcohol, ALCOHOL_IN, MaterialId::PaintedSteel.of(331))] {
        let end = add(exit, inlet);
        let start = step(t.foot, UP, -t.bulge + 0.02);
        let bend_at = [start[0], start[1] - 0.34, start[2]];
        let above = [end[0], bend_at[1] - 0.22, end[2]];
        m.pipe(&[start, bend_at, above, end], 0.068, 0.14, 22, skin);
        m.flange(step(start, UP, -0.10), UP, 0.068, skin);
        let valve = [end[0], l.deck + 0.18, end[2]];
        m.gate_valve(valve, UP, [if t.foot[0] < 0.0 { -0.5 } else { 0.5 }, 0.0, 1.0], 0.068, skin, red);
    }
    // Fill lines run back over the deck to the edge.
    let cold = MaterialId::FrostedAluminum.of(332);
    let a = oxygen.foot;
    m.pipe(
        &[
            [a[0] - 0.4, a[1] - 0.25, a[2] - 0.3],
            [a[0] - 0.4, l.deck + 0.35, a[2] - 0.6],
            [a[0] - 0.4, l.deck + 0.35, -7.2],
            [a[0] - 0.4, 2.2, -7.62],
            [a[0] - 0.4, 0.8, -8.6],
        ],
        0.05,
        0.16,
        18,
        cold,
    );
    m.gate_valve([a[0] - 0.4, l.deck + 0.35, -3.9], [0.0, 0.0, 1.0], UP, 0.05, cold, red);
}

/// Vent, relief valves, gauges and platforms on top of the tanks.
fn tops(m: &mut Mesh, l: &StandLayout, oxygen: &Tank, alcohol: &Tank) {
    let cold = oxygen.skin;
    let steel = MaterialId::BareSteel.of(340);
    let top = |t: &Tank| step(t.foot, UP, t.barrel + t.bulge);
    let o = top(oxygen);
    m.revolve(step(o, UP, -0.04), UP, &[(0.0, 0.26), (0.09, 0.26), (0.09, 0.32), (0.12, 0.32), (0.12, 0.0)], 32, cold);
    m.bolt_circle(step(o, UP, 0.08), UP, 0.29, 16, 0.022, steel);
    // The vent climbs to its own mast and opens upward.
    let v = l.vent;
    let vent = MaterialId::FrostedAluminum.of(341);
    m.pipe(&[step(o, UP, 0.06), step(o, UP, 0.62), [v[0], o[1] + 0.62, v[2]], [v[0], v[1] - 0.02, v[2]]], 0.055, 0.18, 20, vent);
    m.flange([v[0], o[1] + 0.95, v[2]], UP, 0.055, vent);
    m.revolve([v[0], v[1] - 0.10, v[2]], UP, &[(0.0, 0.056), (0.02, 0.075), (0.10, 0.075), (0.10, 0.05), (0.0, 0.045)], 24, vent);
    m.beam([0.35, l.tower_top, v[2]], [0.35, o[1] + 0.5, v[2]], Section::Angle(0.06, 0.06), [1.0, 0.0, 0.0], MaterialId::RustySteel.of(342));
    m.beam([0.35, o[1] + 0.55, v[2] - 0.06], [v[0], o[1] + 0.55, v[2] - 0.06], Section::Angle(0.06, 0.06), UP, MaterialId::RustySteel.of(343));
    for (t, x) in [(oxygen, 0.45), (oxygen, -0.5), (alcohol, 0.3), (alcohol, -0.35)] {
        let p = step(add(top(t), [x, 0.0, 0.1]), UP, -t.bulge * 0.12 * (x / 0.4) * (x / 0.4));
        m.rod(p, step(p, UP, 0.22), 0.022, 10, steel);
        m.revolve(
            step(p, UP, 0.22),
            UP,
            &[(0.0, 0.0), (0.0, 0.05), (0.05, 0.05), (0.07, 0.032), (0.24, 0.032), (0.26, 0.018), (0.34, 0.018), (0.34, 0.0)],
            16,
            MaterialId::Copper.of(344),
        );
    }
    let a = top(alcohol);
    m.revolve(step(a, UP, -0.03), UP, &[(0.0, 0.2), (0.07, 0.2), (0.07, 0.25), (0.10, 0.25), (0.10, 0.0)], 28, alcohol.skin);
    m.pipe(
        &[step(a, UP, 0.05), step(a, UP, 0.45), [a[0] + 0.5, a[1] + 0.45, a[2] - 0.6], [a[0] + 0.5, a[1] + 0.45, -4.6], [a[0] + 0.5, l.deck + 1.2, -4.9]],
        0.03,
        0.14,
        14,
        MaterialId::PaintedSteel.of(345),
    );
}

/// A glass level tube with its two valves, on the front of the alcohol tank.
fn sight_glass(m: &mut Mesh, t: &Tank) {
    let d = [sin(0.75), 0.0, cos(0.75)];
    let place = Place::facing(add(t.foot, step([0.0; 3], d, t.radius)), d, UP);
    let steel = MaterialId::BareSteel.of(350);
    for y in [0.35, 2.35] {
        m.rod(place.point([0.0, y, 0.0]), place.point([0.0, y, 0.12]), 0.014, 8, steel);
        m.handwheel(place.point([0.07, y, 0.10]), place.x, 0.035, MaterialId::RedPaint.of(351));
        m.rod(place.point([0.0, y, 0.10]), place.point([0.07, y, 0.10]), 0.009, 6, steel);
    }
    m.rod(place.point([0.0, 0.30, 0.10]), place.point([0.0, 2.40, 0.10]), 0.013, 10, MaterialId::DarkGlass.of(352));
    for x in [-0.02, 0.02] {
        m.rod(place.point([x, 0.32, 0.10]), place.point([x, 2.38, 0.10]), 0.003, 5, steel);
    }
}
