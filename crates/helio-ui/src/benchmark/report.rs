//! What a benchmark found, for a person and for a program.

use std::fmt::Write;

use super::{MINIMUM, RECOMMENDED, Sample, Test};
use crate::camera::SHOTS;
use crate::frame_times::Summary;

/// The computer, as it describes itself.
#[derive(Clone, Debug, Default)]
pub struct Machine {
    pub system: String,
    pub graphics: String,
    /// Metal, Vulkan, DirectX or WebGPU.
    pub interface: String,
    pub driver: String,
    /// Drawn by the processor, so the numbers say nothing about a real graphics card.
    pub software: bool,
}

/// Graphics card time of one group of passes, ms.
#[derive(Clone, Debug, PartialEq)]
pub struct PassTime {
    pub name: String,
    pub average: f64,
    pub worst: f64,
}

/// Adds up what the graphics card says frame by frame.
#[derive(Clone, Debug, Default)]
pub struct PassTimes {
    sums: Vec<(&'static str, f64, f64)>,
    /// To measure only: what whole pictures take, by the parts of the cloud's step that they do.
    kinds: Vec<(String, Vec<f64>)>,
    pub scene: u32,
    frames: u32,
}

impl PassTimes {
    /// One frame: names in the order of drawing, and ms.
    pub fn add(&mut self, frame: &[(&'static str, f32)]) {
        self.frames += 1;
        let parts: Vec<_> = frame.iter().map(|(name, _)| *name).filter(|name| name.starts_with("air ") || name.starts_with("first rays")).collect();
        let kind = if parts.is_empty() { "nothing".to_owned() } else { parts.join(" + ") };
        let whole = frame.iter().map(|(_, ms)| f64::from(*ms)).sum::<f64>();
        let kind = format!("{kind}, from {} s", self.scene);
        match self.kinds.iter_mut().find(|(k, _)| *k == kind) {
            Some((_, all)) => all.push(whole),
            None => self.kinds.push((kind, vec![whole])),
        }
        for (i, (name, _)) in frame.iter().enumerate() {
            // A pass that runs twice, for the reflection in wet ground, counts as one.
            if frame[..i].iter().any(|(n, _)| n == name) {
                continue;
            }
            let ms = frame.iter().filter(|(n, _)| n == name).map(|(_, ms)| f64::from(*ms)).sum::<f64>();
            match self.sums.iter_mut().find(|(n, ..)| n == name) {
                Some((_, sum, worst)) => (*sum, *worst) = (*sum + ms, worst.max(ms)),
                None => self.sums.push((name, ms, ms)),
            }
        }
    }

    pub fn list(&self) -> Vec<PassTime> {
        let mut list: Vec<_> =
            self.sums.iter().map(|(name, sum, worst)| PassTime { name: (*name).into(), average: sum / f64::from(self.frames), worst: *worst }).collect();
        for (kind, all) in &self.kinds {
            let mut all = all.clone();
            all.sort_by(f64::total_cmp);
            list.push(PassTime {
                name: format!("median and 95% of {} pictures with {kind}", all.len()),
                average: all[all.len() / 2],
                worst: all[all.len() * 95 / 100],
            });
        }
        list
    }
}

#[derive(Clone, Debug)]
pub struct Report {
    /// What it is judged by.
    pub test: Test,
    pub build: String,
    pub machine: Machine,
    pub quality: String,
    pub size: [u32; 2],
    /// Zero if the pictures went into memory only.
    pub window: [u32; 2],
    /// Whether frames waited for the screen, in a word or two.
    pub vsync: &'static str,
    pub frames: Summary,
    /// Processor time outside and inside our renderer, average ms.
    pub host_ms: f64,
    pub renderer_ms: f64,
    /// Empty if the graphics card can't time its own work.
    pub passes: Vec<PassTime>,
    /// Bytes, if the system tells. On a Mac the graphics memory is in it.
    pub peak_memory: Option<u64>,
    /// Bytes on the graphics card, if it has memory of its own and says so.
    pub graphics_memory: Option<u64>,
    pub shots: Vec<(&'static str, Summary)>,
}

/// A row of docs/tech/03, section 11, and the parts of the picture that share it.
struct Row {
    name: &'static str,
    /// At Minimum and at Recommended, ms.
    minimum: f64,
    recommended: f64,
    parts: &'static [&'static str],
}

const ROWS: [Row; 4] = [
    Row { name: "stand", minimum: 4.0, recommended: 2.0, parts: &["solids", "surfaces"] },
    Row { name: "fire and steam", minimum: 3.5, recommended: 2.0, parts: &["steam air", "steam light", "steam", "jet"] },
    Row { name: "lens", minimum: 2.5, recommended: 1.5, parts: &["averaging", "lens"] },
    Row { name: "interface", minimum: 1.0, recommended: 0.5, parts: &["interface"] },
];

/// What the experiment says.
#[derive(Clone, Debug, PartialEq)]
pub enum GoAhead {
    Yes,
    No(String),
    /// This run was not the one that the experiment describes.
    NotJudged(String),
}

impl std::fmt::Display for GoAhead {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            GoAhead::Yes => f.write_str("yes"),
            GoAhead::No(why) => write!(f, "no, {why}"),
            GoAhead::NotJudged(why) => write!(f, "not judged, {why}"),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub verdict: String,
    pub average: String,
    pub low: String,
    pub goals: String,
    pub slowest: String,
}

impl Report {
    /// The parts that come from the timed frames. The host fills in the rest.
    pub fn from_samples(samples: &[(usize, Sample)]) -> Option<Report> {
        let frames = Summary::of(samples.iter().map(|(_, s)| s.frame))?;
        let mean_ms = |pick: fn(&Sample) -> f32| samples.iter().map(|(_, s)| f64::from(pick(s))).sum::<f64>() / samples.len() as f64 * 1000.0;
        let shots = SHOTS.iter().enumerate().filter_map(|(i, shot)| {
            let of_shot = samples.iter().filter(|(k, _)| *k == i).map(|(_, s)| s.frame);
            Some((shot.name, Summary::of(of_shot)?))
        });
        Some(Report {
            test: MINIMUM,
            build: String::new(),
            machine: Machine::default(),
            quality: String::new(),
            size: super::SIZE,
            window: [0, 0],
            vsync: "",
            frames,
            host_ms: mean_ms(|s| s.host),
            renderer_ms: mean_ms(|s| s.renderer),
            passes: vec![],
            peak_memory: None,
            graphics_memory: None,
            shots: shots.collect(),
        })
    }

    /// The few lines worth showing on a card.
    pub fn card(&self) -> Card {
        let f = &self.frames;
        let slowest = self.passes.iter().max_by(|a, b| a.average.total_cmp(&b.average));
        Card {
            verdict: self.verdict(),
            average: format!("{:.1} frames a second", f.average_fps()),
            low: format!("{:.1} in the slowest hundredth     longest frame {:.0} ms", f.low_fps(), f.longest_ms),
            goals: format!("{} frames a second: {}      Go-ahead ({}): {}", self.test.goal, yes(self.reaches(self.test.goal)), self.test.id, self.go_ahead()),
            slowest: slowest.map_or("The graphics card didn't time its own passes".into(), |p| {
                format!("Most of the graphics card's time: {}, {:.1} ms a frame", p.name, p.average)
            }),
        }
    }

    pub fn reaches(&self, fps: f64) -> bool {
        self.frames.average_fps() >= fps
    }

    /// What the parts that share a row take together, ms. `sum` would make it -0.0 without any.
    fn together(&self, row: &Row) -> f64 {
        self.passes.iter().filter(|p| row.parts.contains(&p.name.as_str())).map(|p| p.average).fold(0.0, |sum, ms| sum + ms)
    }

    /// The experiments allow a row twice its budget, ms.
    fn limit(&self, row: &Row) -> f64 {
        2.0 * if self.test == RECOMMENDED { row.recommended } else { row.minimum }
    }

    /// The rows that take over twice their budget.
    fn slow_rows(&self) -> Vec<&'static str> {
        ROWS.iter().filter(|row| self.together(row) > self.limit(row)).map(|row| row.name).collect()
    }

    /// The whole frame stays within one and a half times its budget and no row takes over twice its own.
    pub fn go_ahead(&self) -> GoAhead {
        let slow = self.slow_rows();
        let test = &self.test;
        if self.machine.software {
            GoAhead::NotJudged("drawn without a graphics card".into())
        } else if self.quality != test.quality || self.size != test.size {
            GoAhead::NotJudged(format!("it needs {} settings at {} x {}", test.quality, test.size[0], test.size[1]))
        } else if !self.reaches(test.least) {
            GoAhead::No(format!("under {} frames a second", test.least))
        } else if !slow.is_empty() {
            GoAhead::No(format!("over twice the budget: {}", slow.join(", ")))
        } else if self.passes.is_empty() {
            GoAhead::NotJudged("this graphics card doesn't time its own work".into())
        } else {
            GoAhead::Yes
        }
    }

    /// One plain sentence.
    pub fn verdict(&self) -> String {
        if self.machine.software {
            return "Drawn without a graphics card: these numbers say nothing about a real one.".into();
        }
        let slow = self.slow_rows();
        let passes = if slow.is_empty() { String::new() } else { format!(" Over twice their budget: {}.", slow.join(", ")) };
        let Test { goal, least, .. } = self.test;
        let speed = if self.reaches(goal) {
            format!("Reaches the goal of {goal} frames a second.")
        } else if self.reaches(least) {
            format!("Below the goal of {goal}, above the {least} needed to go ahead.")
        } else {
            format!("Too slow: below the {least} frames a second needed to go ahead.")
        };
        format!("{speed}{passes}")
    }

    pub fn text(&self) -> String {
        let mut t = String::new();
        let f = &self.frames;
        let _ = writeln!(t, "HELIOPAUSE benchmark ({}), build {}", self.test.id, self.build);
        let _ = writeln!(t, "{}", self.verdict());
        let _ = writeln!(t, "\nAverage        {:6.1} fps  {:6.2} ms", f.average_fps(), f.average_ms);
        let _ = writeln!(t, "1% low         {:6.1} fps  {:6.2} ms", f.low_fps(), f.worst_percent_ms);
        let _ = writeln!(t, "Median                     {:6.2} ms", f.median_ms);
        let _ = writeln!(t, "Longest frame              {:6.2} ms   of {} frames", f.longest_ms, f.frames);
        for (name, fps) in [("Goal", self.test.goal), ("Least", self.test.least)] {
            let _ = writeln!(t, "{name:<16} {fps:4.0} fps  {}", yes(self.reaches(fps)));
        }
        let _ = writeln!(t, "Go-ahead ({})  {}", self.test.id, self.go_ahead());
        let window = match self.window {
            [0, 0] => "no window".into(),
            [w, h] => format!("window {w} x {h}, vsync {}", self.vsync),
        };
        let _ = writeln!(t, "\nPicture        {} x {} inside, {} settings, {window}", self.size[0], self.size[1], self.quality);
        let m = &self.machine;
        let _ = writeln!(t, "Computer       {}\nGraphics       {} ({}) {}", m.system, m.graphics, m.interface, m.driver);
        if let Some(bytes) = self.peak_memory {
            let _ = writeln!(t, "Peak memory    {:.2} GB", bytes as f64 / 1e9);
        }
        if let Some(bytes) = self.graphics_memory {
            let _ = writeln!(t, "Graphics mem.  {:.2} GB", bytes as f64 / 1e9);
        }
        let _ =
            writeln!(t, "\nProcessor per frame: our renderer {:.2} ms, everything else (engine, input, simulation) {:.2} ms", self.renderer_ms, self.host_ms);
        if self.passes.is_empty() {
            let _ = writeln!(t, "Graphics per pass: this graphics card or browser doesn't time its own work");
        } else {
            let _ = writeln!(t, "Graphics per frame, ms         average   worst   limit");
            for row in &ROWS {
                let _ = writeln!(t, "  {:<26} {:9.2} {:15.1}", row.name, self.together(row), self.limit(row));
                for p in row.parts.iter().filter_map(|part| self.passes.iter().find(|p| p.name == *part)) {
                    let _ = writeln!(t, "    {:<24} {:9.2} {:7.2}", p.name, p.average, p.worst);
                }
            }
        }
        let _ = writeln!(t, "By camera                  average  1% low");
        for (name, s) in &self.shots {
            let _ = writeln!(t, "  {name:<24} {:5.1}   {:5.1} fps", s.average_fps(), s.low_fps());
        }
        t
    }

    pub fn json(&self) -> String {
        let f = &self.frames;
        let m = &self.machine;
        let passes: Vec<_> =
            self.passes.iter().map(|p| format!("{{\"name\":{},\"average_ms\":{:.3},\"worst_ms\":{:.3}}}", quoted(&p.name), p.average, p.worst)).collect();
        let bytes = |amount: Option<u64>| amount.map_or("null".into(), |b| b.to_string());
        let shots: Vec<_> = self
            .shots
            .iter()
            .map(|(name, s)| format!("{{\"camera\":{},\"fps\":{:.2},\"low_fps\":{:.2},\"frames\":{}}}", quoted(name), s.average_fps(), s.low_fps(), s.frames))
            .collect();
        format!(
            "{{\"schema\":\"heliopause.benchmark.2\",\"test\":{},\"build\":{},\"system\":{},\"graphics\":{},\"interface\":{},\"driver\":{},\"software\":{},\"quality\":{},\
             \"size\":[{},{}],\"window\":[{},{}],\"vsync\":{},\"frames\":{},\"average_fps\":{:.2},\"low_fps\":{:.2},\"average_ms\":{:.3},\"median_ms\":{:.3},\
             \"worst_percent_ms\":{:.3},\"longest_ms\":{:.3},\"renderer_cpu_ms\":{:.3},\"host_cpu_ms\":{:.3},\"peak_memory_bytes\":{},\"graphics_memory_bytes\":{},\
             \"goal_fps\":{},\"least_fps\":{},\"go_ahead\":{},\
             \"passes\":[{}],\"cameras\":[{}]}}\n",
            quoted(self.test.id),
            quoted(&self.build),
            quoted(&m.system),
            quoted(&m.graphics),
            quoted(&m.interface),
            quoted(&m.driver),
            m.software,
            quoted(&self.quality),
            self.size[0],
            self.size[1],
            self.window[0],
            self.window[1],
            quoted(self.vsync),
            f.frames,
            f.average_fps(),
            f.low_fps(),
            f.average_ms,
            f.median_ms,
            f.worst_percent_ms,
            f.longest_ms,
            self.renderer_ms,
            self.host_ms,
            bytes(self.peak_memory),
            bytes(self.graphics_memory),
            self.test.goal,
            self.test.least,
            quoted(&self.go_ahead().to_string()),
            passes.join(","),
            shots.join(","),
        )
    }
}

/// Two lines for each run, for somebody who sends back nothing but a picture of the screen. They begin with the quality,
/// by which `bench/scene/windows/start-speed-test.cmd` finds them.
pub fn summary(reports: &[Report]) -> String {
    let lines = |r: &Report| {
        let (f, [w, h]) = (&r.frames, r.size);
        let speed = format!("{:6.1} fps, slowest 1% {:6.1} fps, longest frame {:4.0} ms", f.average_fps(), f.low_fps(), f.longest_ms);
        let rows: Vec<_> = ROWS.iter().map(|row| format!("{} {:.2} of {:.1} ms", row.name, r.together(row), r.limit(row))).collect();
        let passes = if r.passes.is_empty() { "this graphics card doesn't time its own work".into() } else { rows.join(", ") };
        let name = &r.quality;
        format!("{name:<12} {w} x {h}, {:<7} {speed}, go-ahead on this card {}\n{name:<12} {passes}\n", r.machine.interface, r.go_ahead())
    };
    reports.iter().map(lines).collect()
}

fn yes(is_so: bool) -> &'static str {
    if is_so { "yes" } else { "no" }
}

fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => out.extend(['\\', c]),
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(frame: f32) -> Report {
        let samples: Vec<_> = (0..100).map(|i| (i % 7, Sample { frame, host: 0.001, renderer: 0.002 })).collect();
        Report::from_samples(&samples).unwrap()
    }

    #[test]
    fn goals_are_judged_on_the_average() {
        assert!(report(0.030).verdict().starts_with("Reaches"));
        assert!(report(0.040).verdict().starts_with("Below"));
        assert!(report(0.060).verdict().starts_with("Too slow"));
    }

    #[test]
    fn recommended_has_goals_and_limits_of_its_own() {
        let mut r = Report { test: RECOMMENDED, quality: "Recommended".into(), size: [2560, 1440], ..report(0.020) };
        r.passes = vec![pass("jet", 1.0), pass("steam", 2.9)];
        assert_eq!((r.go_ahead(), r.verdict().starts_with("Below the goal of 60")), (GoAhead::Yes, true));
        r.passes[0].average = 1.2;
        assert_eq!(r.go_ahead(), GoAhead::No("over twice the budget: fire and steam".into()));
        let slow = Report { passes: vec![pass("jet", 1.0)], frames: report(0.026).frames, ..r.clone() };
        assert_eq!(slow.go_ahead(), GoAhead::No("under 40 frames a second".into()));
        assert!(matches!(Report { size: super::super::SIZE, ..r }.go_ahead(), GoAhead::NotJudged(_)));
    }

    #[test]
    fn every_row_has_the_limits_of_its_test() {
        // Twice the rows of docs/tech/03, section 11.
        let limits = |test: Test| ROWS.each_ref().map(|row| (row.name, Report { test, ..report(0.030) }.limit(row)));
        assert_eq!(limits(MINIMUM), [("stand", 8.0), ("fire and steam", 7.0), ("lens", 5.0), ("interface", 2.0)]);
        assert_eq!(limits(RECOMMENDED), [("stand", 4.0), ("fire and steam", 4.0), ("lens", 3.0), ("interface", 1.0)]);
    }

    #[test]
    fn a_summary_says_how_fast_each_run_was_and_what_took_how_long() {
        let recommended = Report { test: RECOMMENDED, quality: "Recommended".into(), passes: vec![pass("jet", 1.25), pass("steam", 7.5)], ..report(0.020) };
        let text = summary(&[recommended, Report { quality: "Minimum".into(), ..report(0.010) }]);
        let lines: Vec<_> = text.lines().collect();
        assert!(lines.len() == 4 && lines[0].contains("  50.0 fps") && lines[2].contains(" 100.0 fps"), "{text}");
        assert!(lines[1].starts_with("Recommended  stand 0.00 of 4.0 ms, fire and steam 8.75 of 4.0 ms, lens"), "{text}");
        assert!(lines[3].starts_with("Minimum      this graphics card doesn't time"), "{text}");
    }

    #[test]
    fn a_software_driver_gets_no_verdict() {
        let mut r = report(0.030);
        r.machine.software = true;
        assert!(r.verdict().contains("without a graphics card"));
    }

    fn pass(name: &str, average: f64) -> PassTime {
        PassTime { name: name.into(), average, worst: 9.0 }
    }

    #[test]
    fn parts_that_share_a_row_are_judged_together() {
        let mut r = report(0.030);
        r.quality = "Minimum".into();
        r.passes = vec![pass("jet", 2.0), pass("steam", 4.9), pass("lens", 4.9)];
        assert_eq!(r.go_ahead(), GoAhead::Yes);
        r.passes[0].average = 2.2;
        assert!(r.verdict().ends_with("Over twice their budget: fire and steam."), "{}", r.verdict());
        assert!(matches!(r.go_ahead(), GoAhead::No(_)));
        assert!(r.text().contains("fire and steam") && r.text().contains("7.0"));
    }

    #[test]
    fn only_the_described_test_gives_a_go_ahead() {
        let mut r = report(0.030);
        r.quality = "Minimum".into();
        assert!(matches!(r.go_ahead(), GoAhead::NotJudged(_)), "without times per pass");
        r.passes = vec![pass("jet", 2.0)];
        assert_eq!(r.go_ahead(), GoAhead::Yes);
        r.size = [320, 180];
        assert!(matches!(r.go_ahead(), GoAhead::NotJudged(_)));
        assert!(matches!(Report { size: super::super::SIZE, ..report(0.060) }.go_ahead(), GoAhead::NotJudged(_)));
    }

    #[test]
    fn passes_that_run_twice_are_added_up() {
        let mut times = PassTimes::default();
        times.add(&[("jet", 1.0), ("lens", 2.0), ("jet", 3.0)]);
        times.add(&[("jet", 1.0), ("lens", 4.0), ("jet", 1.0)]);
        let expected = [("jet", 3.0, 4.0), ("lens", 3.0, 4.0)].map(|(name, average, worst)| PassTime { name: name.into(), average, worst });
        assert_eq!(times.list(), expected);
    }

    #[test]
    fn json_escapes() {
        assert_eq!(quoted("a\"b\\c\n"), "\"a\\\"b\\\\c \"");
        let mut r = report(0.030);
        r.machine.graphics = "Apple \"M6\"".into();
        assert!(r.json().contains("\"graphics\":\"Apple \\\"M6\\\"\""));
    }
}
