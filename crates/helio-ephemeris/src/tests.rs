use alloc::vec::Vec;

use helio_time::TICKS_PER_DAY;

use super::*;

const FILE: &[u8] = include_bytes!("../tables/planets.bin");
/// Some time in March 2016.
const SOME_TIME: SimTime = SimTime(5_123_456_789_012_345);

fn sky() -> Ephemeris {
    Ephemeris::from_file(FILE).expect("the table can be read")
}

fn body(sky: &Ephemeris, name: &str) -> BodyId {
    sky.find(name).expect("the body exists")
}

/// The values are DE440's, read with SPICE.
#[test]
fn bodies_are_where_de440_has_them() {
    let sky = sky();
    let known = [
        ("sun", [564095752.3836, 284716586.5705, 96932238.8446], [-0.09150419631595, 11.09201372947, 4.793488760787]),
        ("mercury", [46633665002.3298, 18324410031.7526, 4957671337.9219], [-27606.40828914, 40927.85905302, 24723.87904199]),
        ("earth", [-147630088157.0585, -16300272202.1653, -7092471290.0412], [3112.737750641, -27214.25594218, -11798.274478]),
        ("mars system", [-197682584438.3941, -121244183081.4279, -50293747033.5517], [14302.33596316, -16320.66236107, -7872.289234602]),
        ("neptune system", [4196103100015.457, -1418444496822.636, -685045616691.9767], [1872.667201315, 4757.861214036, 1900.796310324]),
        ("moon", [-147891854447.0396, -16594600430.4111, -7185645160.0565], [3864.584863875, -27794.43944029, -12000.07431164]),
    ];
    for (name, r, v) in known {
        let state = sky.state(body(&sky, name), FrameId::Barycentric, SOME_TIME.into());
        assert!((state.r - r.into()).length() < 0.02, "{name} is {} m off", (state.r - r.into()).length());
        assert!((state.v - v.into()).length() < 2e-6, "{name}");
    }
}

/// The values are those of pck00011, read with SPICE.
#[test]
fn bodies_turn_as_pck00011_says() {
    let sky = sky();
    let known = [
        ("mercury", [0.934545864694, 0.344966854913, 0.087303469549], [0.091336495435, -0.469667809104, 0.87810579869]),
        ("moon", [0.599212996189, 0.724569707658, 0.340503339106], [-0.004342496678, -0.42236785184, 0.906414110909]),
        ("mars system", [-0.894613740668, -0.227521664597, 0.38457788177], [0.446135338236, -0.40647360659, 0.797334601734]),
        ("jupiter system", [-0.138936756198, 0.894775888709, 0.424349722236], [-0.014596857064, -0.430309497166, 0.902563387476]),
    ];
    for (name, prime, pole) in known {
        let axes = sky.axes(body(&sky, name), SOME_TIME.into());
        assert!((axes.prime - prime.into()).largest() < 1e-10 && (axes.pole - pole.into()).largest() < 1e-10, "{name}");
    }
}

#[test]
fn a_difference_of_places_loses_nothing_to_the_barycenter() {
    let sky = sky();
    let [earth, moon, mars] = ["earth", "moon", "mars system"].map(|name| body(&sky, name));
    assert_eq!(sky.place(moon, FrameId::Body(earth)).count, 1);
    for (a, b) in [(moon, earth), (earth, moon), (mars, moon), (moon, moon)] {
        let direct = sky.state(a, FrameId::Body(b), SOME_TIME.into());
        let through = sky.state(a, FrameId::Barycentric, SOME_TIME.into()) - sky.state(b, FrameId::Barycentric, SOME_TIME.into());
        assert!((direct.r - through.r).length() < 2e-4 && (direct.v - through.v).length() < 1e-10);
    }
}

/// There and back, between any two frames, also those of the barycenter.
#[test]
fn a_shift_says_the_same_as_a_state() {
    let sky = sky();
    let frames: Vec<FrameId> = [FrameId::Barycentric].into_iter().chain(sky.bodies().map(|(id, _)| FrameId::Body(id))).collect();
    let craft = State { r: DVec3::new(4e8, -3e8, 1e8), v: DVec3::new(1e3, 0.0, 5.0) };
    for &from in &frames {
        for &to in &frames {
            let shift = sky.shift(from, to, SOME_TIME.into());
            assert_eq!((shift.from, shift.to), (from, to));
            let back = sky.shift(to, from, SOME_TIME.into()).apply(shift.apply(craft, from), to);
            assert!((back.r - craft.r).length() < 3e-3 && (back.v - craft.v).length() < 1e-9, "{from:?} {to:?}");
            // The center of a body is at zero in its own frame.
            if let FrameId::Body(body) = to {
                assert!(shift.apply(sky.state(body, from, SOME_TIME.into()), from).r.length() < 3e-3, "{from:?} {to:?}");
            }
        }
    }
}

#[test]
fn all_places_at_once_are_the_same_places() {
    let sky = sky();
    for (origin, _) in sky.bodies() {
        let mut seen = Seen::default();
        sky.around(origin, SOME_TIME).places(SOME_TIME.into(), &mut seen);
        for (id, _) in sky.bodies() {
            assert_eq!(seen.bodies[usize::from(id.0)], sky.state(id, FrameId::Body(origin), SOME_TIME.into()).r);
        }
    }
}

/// At a joint the old segment still says where a body is to 1 cm and 1e-5 m/s (ORB-M1).
///
/// A craft about the body keeps to the old segments up to the joint and takes on the jump there (ORB-M6). No acceptance test
/// would notice if it didn't.
#[test]
fn jumps_a_little_at_its_joints_and_nowhere_else() {
    let sky = sky();
    let mut seen = Seen::default();
    for (id, body) in sky.bodies() {
        let joint = sky.next_joint(id, FrameId::Barycentric, SOME_TIME).expect("it moves");
        assert!(joint > SOME_TIME);
        assert_eq!(sky.next_joint(id, FrameId::Barycentric, joint.plus_ticks(-1)), Some(joint));
        let jump = sky.jump(id, SOME_TIME, joint).by;
        assert!(jump.r.length() < 0.01 && jump.v.length() < 1e-5, "{id:?} jumps {} m and {} m/s", jump.r.length(), jump.v.length());
        assert_eq!(sky.jump(id, SOME_TIME, SOME_TIME.plus_ticks(1)).by, State::default());
        // The old segments put the body where it is now plus the jump, and see every other body from there.
        let around = sky.around(id, SOME_TIME);
        let (old, new) = (around.motion(joint.into()), sky.state(id, FrameId::Barycentric, joint.into()));
        let off = |sign: f64| (old.v - new.v - jump.v * sign).length();
        assert!((old.r - new.r - jump.r).length() < 2e-3 && off(1.0) < 1e-10 && off(-1.0) > 1e-10, "{}", body.name);
        around.places(joint.into(), &mut seen);
        for (other, _) in sky.bodies().filter(|(other, _)| *other != id && !shares_a_table(&sky, *other, id)) {
            let there = sky.state(other, FrameId::Body(id), joint.into()).r;
            assert!((seen.bodies[usize::from(other.0)] - there + jump.r).length() < 2e-3, "{} from {}", sky.body(other).name, body.name);
        }
        assert_eq!(seen.bodies[usize::from(id.0)], DVec3::ZERO);
    }
}

fn shares_a_table(sky: &Ephemeris, a: BodyId, b: BodyId) -> bool {
    sky.place(a, FrameId::Body(b)).count < sky.places[usize::from(a.0)].count + sky.places[usize::from(b.0)].count
}

/// ORB-M6 wants the second derivative of the polynomials, so that all origins describe one motion.
#[test]
fn the_acceleration_is_that_of_the_polynomials() {
    let sky = sky();
    for (id, body) in sky.bodies() {
        let (around, step) = (sky.around(id, SOME_TIME), 1_000 * 10_000_000);
        let v = |ticks: i64| around.motion(SOME_TIME.plus_ticks(ticks).into()).v;
        let known = (v(step) - v(-step)) * (1.0 / 2000.0);
        let a = around.motion(SOME_TIME.into()).a;
        assert!((a - known).length() < 1e-4 * known.length() + 1e-12, "{}: {a:?} and not {known:?}", body.name);
    }
}

#[test]
fn the_sky_ends_on_its_last_day() {
    let sky = sky();
    assert_eq!([FIRST, LAST].map(|t| [-1, 0, 1].map(|n| sky.is_known(t.plus_ticks(n)))), [[false, true, true], [true, true, false]]);
    for (id, _) in sky.bodies() {
        for (other, _) in sky.bodies() {
            assert!(sky.next_joint(other, FrameId::Body(id), LAST.plus_ticks(-1)).is_none_or(|joint| joint == LAST));
        }
        assert!([FIRST, LAST].iter().all(|t| sky.state(id, FrameId::Barycentric, (*t).into()).is_finite()));
    }
}

/// The bodies' numbers against the tables of the documents, read as a person would.
#[test]
fn bodies_are_those_of_the_documents() {
    let constants = include_str!("../../../docs/simulation/reference/constants.md");
    let contract = include_str!("../../../conformance/ground/README.md");
    let sky = sky();
    let number = |cell: &str| cell.chars().filter(|c| c.is_ascii_digit() || *c == '.').collect::<alloc::string::String>().parse::<f64>().ok();
    let row = |start: &str, name: &str, column: usize| {
        let table = constants.split(start).nth(1).expect("the table exists");
        let row = table.lines().find(|line| line.split('|').nth(1).is_some_and(|cell| cell.trim() == name))?;
        number(row.split('|').nth(column)?.split('(').next()?)
    };
    for (_, body) in sky.bodies() {
        let short = body.name.strip_suffix(" system").unwrap_or(&body.name);
        let name = [&short[..1].to_uppercase(), &short[1..]].concat();
        let gm = match short {
            "moon" => row("| Moon | GM,", "Moon", 2),
            "sun" | "earth" => row("| Body | GM of", &name, 3),
            _ => row("| Body | GM of", &name, 2),
        };
        assert_eq!(gm.map(helio_units::cubic_kilometers), Some(body.gm), "{name}");
        let in_text = |after: &str| number(constants.split(after).nth(1)?.split(" km").next()?);
        let radius = match short {
            "sun" => in_text("these mean radii: "),
            "pluto" => in_text("for the Sun and "),
            _ => row("| Body | Equatorial", &name, 3),
        };
        assert_eq!(radius.map(helio_units::kilometers), Some(body.radius), "{name}");
        let sphere = contract.split(&alloc::format!("| `{}` | ", body.name)).nth(1).and_then(|rest| number(rest.split('|').next()?));
        assert_eq!(sphere.map(helio_units::kilometers), body.sphere, "{name}");
        assert_eq!(body.planet, (short == "moon").then(|| self::body(&sky, "earth")));
    }
}

#[test]
fn polynomials_say_the_same_as_states() {
    let sky = sky();
    let [earth, moon, venus] = ["earth", "moon", "venus"].map(|name| body(&sky, name));
    for (a, b) in [(moon, FrameId::Body(earth)), (venus, FrameId::Body(moon)), (earth, FrameId::Barycentric)] {
        let end = sky.next_joint(a, b, SOME_TIME).expect("they move").min(SOME_TIME.plus_ticks(TICKS_PER_DAY / 3));
        let [r, v] = sky.path(a, b, SOME_TIME, end);
        for way in [0.0, 0.3, 1.0] {
            let state = sky.state(a, b, Moment::within(SOME_TIME, end.since(SOME_TIME), way * 0.999_999));
            let at = |p: &[Bernstein; 3]| DVec3::from(p.each_ref().map(|axis| axis.at(way * 0.999_999)));
            assert!((at(&r) - state.r).length() < 1e-3 && (at(&v) - state.v).length() < 1e-7);
        }
        assert!(state_speed(&sky, a, b) < sky.speed_limit(a, b) && sky.speed_limit(a, b) < 150e3);
    }
}

fn state_speed(sky: &Ephemeris, a: BodyId, b: FrameId) -> f64 {
    sky.state(a, b, SOME_TIME.into()).v.length()
}

/// The search for events stands on it: a limit that is too low could hide one.
#[test]
fn no_body_is_faster_than_its_limit() {
    let sky = sky();
    for table in &sky.tables {
        // The derivative of a series is largest at an end more often than anywhere else.
        let ends = |n: usize| [0, table.length.0].map(|ticks| table.motion(n, table.start.plus_ticks(n as i64 * table.length.0 + ticks).into()).v.length());
        let fastest = (0..table.segments.len()).flat_map(ends).fold(0.0, helio_math::max);
        assert!((fastest..3.0 * fastest).contains(&table.limit), "{} m/s and a limit of {} m/s", fastest, table.limit);
    }
    // A single term reaches it at the end: T₁₃ rises there by 13² over half a segment.
    let mut series = [[0.0; 14]; 3];
    series[0][13] = 1.0;
    let table = Table::new(SimTime(0), helio_time::SimDuration::from_seconds(2), Vec::from([series]));
    assert_eq!((table.limit, table.motion(0, SimTime(20_000_000).into()).v.x), (169.0, 169.0));
}

#[test]
fn the_pole_is_smooth_between_its_polynomials() {
    let sky = sky();
    for (id, body) in sky.bodies() {
        let (path, end) = sky.pole_path(id, SOME_TIME, SOME_TIME.plus_ticks(30 * TICKS_PER_DAY));
        assert_eq!(end < SOME_TIME.plus_ticks(30 * TICKS_PER_DAY), ["moon", "mars system"].contains(&body.name.as_str()), "{}", body.name);
        for way in [0.05, 0.4, 0.93] {
            let pole = sky.axes(id, Moment::within(SOME_TIME, end.since(SOME_TIME), way)).pole;
            let fitted = DVec3::from(path.each_ref().map(|axis| axis.at(way)));
            assert!((fitted - pole).length() < 1e-12, "{} {}", body.name, (fitted - pole).length());
        }
    }
}

#[test]
fn a_file_that_does_not_match_is_refused() {
    let changed = |at: usize, to: u8| {
        let mut file = Vec::from(FILE);
        file[at] = to;
        Ephemeris::from_file(&file).is_err()
    };
    // The name, the version, the first date, the length of the Sun's segments and their number.
    assert!([0, 8, 12, 28, 36].into_iter().all(|at| changed(at, 77)));
    assert!(Ephemeris::from_file(&FILE[..FILE.len() - 1]).is_err());
    assert!(Ephemeris::from_file(&[FILE, &[0]].concat()).is_err());
}

#[test]
fn the_digest_tells_one_file_from_another() {
    // Anywhere in the numbers of the tables, and in the last ones.
    for at in [FILE.len() / 2, FILE.len() - 100] {
        let mut file = Vec::from(FILE);
        file[at] ^= 1;
        let other = Ephemeris::from_file(&file).expect("it can be read");
        assert_ne!(other.digest(), sky().digest(), "byte {at}");
    }
    assert_eq!(sky().digest(), sky().digest());
}

#[test]
fn bodies_at_rest_stay_there() {
    let still = |name, at: [f64; 3]| (Body::still(name, 1.0, 2.0, None), DVec3::from(at));
    let sky = Ephemeris::at_rest([still("rock", [1.0, 2.0, 3.0]), still("sun", [1.0, 0.0, 0.0])].into());
    let [rock, sun] = ["rock", "sun"].map(|name| body(&sky, name));
    assert_eq!(sky.state(rock, FrameId::Body(sun), SOME_TIME.into()).r, DVec3::new(0.0, 2.0, 3.0));
    assert_eq!((sky.sun(), sky.next_joint(rock, FrameId::Barycentric, SOME_TIME)), (Some(sun), None));
    assert_eq!(sky.axes(rock, SOME_TIME.into()), Axes::ICRF);
    let other = Ephemeris::at_rest([still("rock", [1.0, 2.0, 3.5]), still("sun", [1.0, 0.0, 0.0])].into());
    assert_ne!(sky.digest(), other.digest());
}
