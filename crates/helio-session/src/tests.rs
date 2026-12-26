use super::*;

const FRAME: f32 = 1.0 / 60.0;

fn run(session: &mut Session, controls: &Controls, seconds: f32) -> Vec<String> {
    let mut lines: Vec<String> = vec![];
    for _ in 0..(seconds / FRAME) as u32 {
        session.update(controls, FRAME);
        if let Some(c) = session.caption()
            && lines.last() != Some(&c.line)
        {
            lines.push(c.line.clone());
        }
    }
    lines
}

#[test]
fn holding_the_key_arms_and_does_not_fire() {
    let mut s = Session::new(1);
    run(&mut s, &Controls { switch: true, ..Controls::default() }, 0.3);
    assert_eq!(s.view().step, Step::Safe);
    run(&mut s, &Controls::default(), 1.0);
    run(&mut s, &Controls { switch: true, ..Controls::default() }, 8.0);
    assert_eq!(s.view().step, Step::Armed);
}

#[test]
fn a_second_press_fires_and_a_third_cuts_off() {
    let mut s = Session::new(1);
    let press = Controls { switch: true, ..Controls::default() };
    run(&mut s, &press, 1.5);
    run(&mut s, &Controls::default(), 8.0);
    run(&mut s, &press, 0.1);
    let lines = run(&mut s, &Controls::default(), 20.0);
    assert_eq!(s.view().step, Step::Mainstage);
    for line in ["Three.", "Two.", "One.", "Mainstage."] {
        assert!(lines.iter().any(|l| l == line), "{line} in {lines:?}");
    }
    run(&mut s, &press, 0.1);
    let lines = run(&mut s, &Controls::default(), 7.0);
    assert!(lines.iter().any(|l| l.ends_with("Good test.")), "{lines:?}");
}

#[test]
fn the_take_keeps_to_the_direction() {
    let mut s = Session::new(1);
    s.play_take(false);
    let mut said: Vec<(String, f32)> = vec![];
    while let Some(take) = s.take().copied() {
        s.update(&Controls::default(), FRAME);
        if let Some(c) = s.caption()
            && said.last().is_none_or(|(line, _)| *line != c.line)
        {
            said.push((c.line.clone(), take.time));
        }
    }
    for (line, at) in [("Ignition.", 3.31), ("Mainstage.", 4.1), ("Shutdown.", 17.0)] {
        let when = said.iter().find(|(l, _)| l == line).unwrap_or_else(|| panic!("{line} in {said:?}")).1;
        assert!((when - at).abs() < 0.15, "{line} at {when}");
    }
    assert!(said.last().is_some_and(|(line, at)| line.ends_with("Good test.") && *at < 24.0), "{said:?}");
    assert!(s.rig.shot().is_none(), "the player keeps the camera where the take left it");
}

#[test]
fn the_bunker_is_a_place() {
    let mut s = Session::new(1);
    s.rig.choose(camera::BUNKER);
    let look = Controls { camera: camera::Input { zoom: 1.0, ..camera::Input::default() }, ..Controls::default() };
    assert!(s.update(&look, FRAME).slit, "a look around doesn't take the wall away");
    let walk = Controls { camera: camera::Input { walk: [0.0, 0.0, 1.0], ..camera::Input::default() }, ..Controls::default() };
    run(&mut s, &walk, 3.0);
    assert!(!s.update(&walk, FRAME).slit, "walking out does");

    s.rig.choose(camera::BUNKER);
    s.play_take(false);
    while s.take().is_some() {
        assert!(!s.update(&Controls::default(), FRAME).slit);
    }
}

#[test]
fn a_benchmark_films_the_whole_test() {
    let mut s = Session::new(1);
    s.start_benchmark();
    let mut steps = vec![];
    for _ in 0..6000 {
        s.update(&Controls::default(), FRAME);
        s.record(Sample { frame: FRAME, ..Sample::default() });
        if steps.last() != Some(&s.view().step) {
            steps.push(s.view().step);
        }
        if let Some(samples) = s.take_result() {
            let seconds: f32 = samples.iter().map(|(_, s)| s.frame).sum();
            assert!((seconds - benchmark::LENGTH).abs() < 0.1, "{seconds}");
            assert!(steps.contains(&Step::Mainstage) && steps.contains(&Step::Shutdown), "{steps:?}");
            return;
        }
    }
    panic!("the benchmark never ended");
}
