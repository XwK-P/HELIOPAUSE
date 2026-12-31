//! What a benchmark found, for a person and for a program.

use std::fmt::Write;

use super::{MINIMUM, Pace, RECOMMENDED, Sample, Test, ULTRA};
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
    frames: u32,
}

impl PassTimes {
    /// One frame: names in the order of drawing, and ms.
    pub fn add(&mut self, frame: &[(&'static str, f32)]) {
        self.frames += 1;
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
        self.sums.iter().map(|(name, sum, worst)| PassTime { name: (*name).into(), average: sum / f64::from(self.frames), worst: *worst }).collect()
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
    pub pace: Pace,
    /// The same firing at a steady rate, for the second column. Nothing is judged by it.
    pub steady: Option<Box<Report>>,
}

/// Where the second column begins.
const SECOND: usize = 56;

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
            pace: Pace::Free,
            steady: None,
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
    fn limit(&self, row: &Row) -> Option<f64> {
        match self.test {
            ULTRA => None,
            RECOMMENDED => Some(2.0 * row.recommended),
            _ => Some(2.0 * row.minimum),
        }
    }

    /// The rows that take over twice their budget.
    fn slow_rows(&self) -> Vec<&'static str> {
        ROWS.iter().filter(|row| self.limit(row).is_some_and(|most| self.together(row) > most)).map(|row| row.name).collect()
    }

    /// The whole frame stays within one and a half times its budget and no row takes over twice its own.
    pub fn go_ahead(&self) -> GoAhead {
        let slow = self.slow_rows();
        let test = &self.test;
        if self.machine.software {
            GoAhead::NotJudged("drawn without a graphics card".into())
        } else if *test == ULTRA {
            GoAhead::NotJudged("nothing waits for Ultra".into())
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
        } else if self.test == ULTRA {
            format!("Below the goal of {goal} frames a second.")
        } else if self.reaches(least) {
            format!("Below the goal of {goal}, above the {least} needed to go ahead.")
        } else {
            format!("Too slow: below the {least} frames a second needed to go ahead.")
        };
        format!("{speed}{passes}")
    }

    pub fn text(&self) -> String {
        let mut t = String::new();
        let _ = writeln!(t, "HELIOPAUSE benchmark ({}), build {}", self.test.id, self.build);
        let _ = writeln!(t, "{}\n", self.verdict());
        if let Some(steady) = &self.steady {
            let _ = writeln!(t, "{:SECOND$}{}", self.pace_name(), steady.pace_name());
        }
        self.both(&mut t, |r| {
            let f = &r.frames;
            vec![
                format!("Average        {:6.1} fps  {:6.2} ms", f.average_fps(), f.average_ms),
                format!("1% low         {:6.1} fps  {:6.2} ms", f.low_fps(), f.worst_percent_ms),
                format!("Median                     {:6.2} ms", f.median_ms),
                format!("Longest frame              {:6.2} ms   of {} frames", f.longest_ms, f.frames),
            ]
        });
        let least = (self.test != ULTRA).then_some(("Least", self.test.least));
        for (name, fps) in [("Goal", self.test.goal)].into_iter().chain(least) {
            let _ = writeln!(t, "{name:<16} {fps:4.0} fps  {}", yes(self.reaches(fps)));
        }
        let _ = writeln!(t, "Go-ahead ({})  {}", self.test.id, self.go_ahead());
        self.write_computer(&mut t);
        self.both(&mut t, |r| {
            vec![
                "Processor per frame, ms".into(),
                format!("  our renderer             {:6.2}", r.renderer_ms),
                format!("  engine, input, simulation{:6.2}", r.host_ms),
            ]
        });
        if self.passes.is_empty() {
            let _ = writeln!(t, "Graphics per pass: this graphics card or browser doesn't time its own work");
        } else {
            self.both(&mut t, Report::pass_lines);
        }
        self.both(&mut t, |r| {
            let of_shot = |(name, s): &(&str, Summary)| format!("  {name:<24} {:5.1}   {:5.1} fps", s.average_fps(), s.low_fps());
            [String::from("By camera                  average  1% low")].into_iter().chain(r.shots.iter().map(of_shot)).collect()
        });
        if self.steady.is_some() {
            t += "\nIn the free run some work, such as moving the cloud's air, comes so many times a second, and fast pictures share it.\n\
                  In the steady one each picture has as much of it as in a game that keeps to that rate, however fast it is drawn.\n\
                  The goals and the go-ahead count the free run.\n";
        }
        t
    }

    /// Writes the lines of this firing, and beside each the same line of the steady one.
    fn both(&self, t: &mut String, lines: impl Fn(&Report) -> Vec<String>) {
        let mut beside = self.steady.as_deref().map(&lines).unwrap_or_default().into_iter();
        for line in lines(self) {
            let _ = match beside.next() {
                Some(second) => writeln!(t, "{line:SECOND$}{second}"),
                None => writeln!(t, "{line}"),
            };
        }
    }

    fn pace_name(&self) -> String {
        match self.pace {
            Pace::Free => "Free run".into(),
            Pace::Steady(rate) => format!("Steady {rate}"),
        }
    }

    /// The time of every part of the picture under the row that it shares. Only a free run has limits.
    fn pass_lines(&self) -> Vec<String> {
        let limit = |row: &Row| self.limit(row).filter(|_| self.pace == Pace::Free);
        let head = if limit(&ROWS[0]).is_some() { "   limit" } else { "" };
        let row_lines = |row: &Row| {
            let parts = row.parts.iter().filter_map(|part| self.passes.iter().find(|p| p.name == *part));
            let whole = format!("  {:<26} {:9.2}{}", row.name, self.together(row), limit(row).map_or(String::new(), |ms| format!(" {ms:15.1}")));
            [whole].into_iter().chain(parts.map(|p| format!("    {:<24} {:9.2} {:7.2}", p.name, p.average, p.worst))).collect::<Vec<_>>()
        };
        ["Graphics per frame, ms         average   worst".to_owned() + head].into_iter().chain(ROWS.iter().flat_map(row_lines)).collect()
    }

    /// What it was drawn on, and how.
    fn write_computer(&self, t: &mut String) {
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
        t.push('\n');
    }

    pub fn json(&self) -> String {
        let m = &self.machine;
        let bytes = |amount: Option<u64>| amount.map_or("null".into(), |b| b.to_string());
        let steady = self.steady.as_ref().map_or("null".into(), |r| {
            let rate = if let Pace::Steady(rate) = r.pace { rate.to_string() } else { "null".into() };
            format!("{{\"rate\":{rate},{},{}}}", r.json_of_frames(), r.json_of_parts())
        });
        format!(
            "{{\"schema\":\"heliopause.benchmark.3\",\"test\":{},\"build\":{},\"system\":{},\"graphics\":{},\"interface\":{},\"driver\":{},\"software\":{},\"quality\":{},\
             \"size\":[{},{}],\"window\":[{},{}],\"vsync\":{},{},\"peak_memory_bytes\":{},\"graphics_memory_bytes\":{},\
             \"goal_fps\":{},\"least_fps\":{},\"go_ahead\":{},{},\"steady\":{steady}}}\n",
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
            self.json_of_frames(),
            bytes(self.peak_memory),
            bytes(self.graphics_memory),
            self.test.goal,
            self.test.least,
            quoted(&self.go_ahead().to_string()),
            self.json_of_parts(),
        )
    }

    /// The whole picture's times, as members of an object.
    fn json_of_frames(&self) -> String {
        let f = &self.frames;
        format!(
            "\"frames\":{},\"average_fps\":{:.2},\"low_fps\":{:.2},\"average_ms\":{:.3},\"median_ms\":{:.3},\"worst_percent_ms\":{:.3},\
             \"longest_ms\":{:.3},\"renderer_cpu_ms\":{:.3},\"host_cpu_ms\":{:.3}",
            f.frames,
            f.average_fps(),
            f.low_fps(),
            f.average_ms,
            f.median_ms,
            f.worst_percent_ms,
            f.longest_ms,
            self.renderer_ms,
            self.host_ms,
        )
    }

    /// The times of its parts and from each camera, the same way.
    fn json_of_parts(&self) -> String {
        let pass = |p: &PassTime| format!("{{\"name\":{},\"average_ms\":{:.3},\"worst_ms\":{:.3}}}", quoted(&p.name), p.average, p.worst);
        let shot = |(name, s): &(&str, Summary)| {
            format!("{{\"camera\":{},\"fps\":{:.2},\"low_fps\":{:.2},\"frames\":{}}}", quoted(name), s.average_fps(), s.low_fps(), s.frames)
        };
        let (passes, shots): (Vec<_>, Vec<_>) = (self.passes.iter().map(pass).collect(), self.shots.iter().map(shot).collect());
        format!("\"passes\":[{}],\"cameras\":[{}]", passes.join(","), shots.join(","))
    }
}

/// Adds the result of one firing. A steady one goes beside the free one of the same test.
pub fn gather(reports: &mut Vec<Report>, next: Report) {
    let free = reports.iter_mut().find(|r| next.pace != Pace::Free && r.test == next.test);
    match free {
        Some(free) => free.steady = Some(Box::new(next)),
        None => reports.push(next),
    }
}

/// Up to three lines for each test, for somebody who sends back nothing but a picture of the screen: what it was, how fast
/// it went, and the same at a steady rate. They begin with the quality, by which
/// `bench/scene/windows/start-speed-test.cmd` finds them, and are short enough for a window as wide as the screen.
pub fn summary(reports: &[Report]) -> String {
    let speed = |r: &Report| {
        let f = &r.frames;
        let rows: Vec<_> = ROWS.iter().map(|row| format!("{} {:.2}", row.name, r.together(row))).collect();
        let passes = if r.passes.is_empty() { "this graphics card doesn't time its own work".into() } else { rows.join(", ") + " ms" };
        let (name, pace) = (&r.quality, r.pace_name());
        let whole = format!("{:6.1} fps, {:6.2} ms, slowest 1% {:6.1} fps, longest {:4.0} ms", f.average_fps(), f.average_ms, f.low_fps(), f.longest_ms);
        format!("{name:<12} {pace:<9} {whole}, {passes}\n")
    };
    let lines = |r: &Report| {
        let [w, h] = r.size;
        let window = if r.window == [0, 0] { "no window, " } else { "" };
        let what = format!("{:<12} {w} x {h}, {window}{} on {}, go-ahead: {}\n", r.quality, r.machine.interface, r.machine.graphics, r.go_ahead());
        what + &speed(r) + &r.steady.as_deref().map(speed).unwrap_or_default()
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
        let limits = |test: Test| ROWS.each_ref().map(|row| (row.name, Report { test, ..report(0.030) }.limit(row).unwrap()));
        assert_eq!(limits(MINIMUM), [("stand", 8.0), ("fire and steam", 7.0), ("lens", 5.0), ("interface", 2.0)]);
        assert_eq!(limits(RECOMMENDED), [("stand", 4.0), ("fire and steam", 4.0), ("lens", 3.0), ("interface", 1.0)]);
    }

    #[test]
    fn nothing_waits_for_ultra() {
        let r = Report { test: ULTRA, quality: "Ultra".into(), size: ULTRA.size, passes: vec![pass("steam", 25.0)], ..report(0.030) };
        assert_eq!((r.go_ahead(), r.verdict()), (GoAhead::NotJudged("nothing waits for Ultra".into()), "Below the goal of 60 frames a second.".into()));
        assert!(!r.text().contains("limit") && !r.text().contains("Least"), "{}", r.text());
    }

    /// Free runs at both qualities, and a steady one beside the first.
    fn sitting() -> Vec<Report> {
        let (test, quality) = (RECOMMENDED, "Recommended".to_owned());
        let machine = Machine { graphics: "NVIDIA GeForce RTX 4060 Laptop GPU".into(), interface: "Vulkan".into(), ..Machine::default() };
        let free = Report { test, quality, machine, size: test.size, window: test.size, passes: vec![pass("jet", 1.25), pass("steam", 7.5)], ..report(0.020) };
        let steady = Report { frames: report(0.025).frames, passes: vec![pass("jet", 1.25), pass("steam", 9.0)], pace: Pace::Steady(60.0), ..free.clone() };
        let mut all = vec![];
        for next in [free, Report { quality: "Minimum".into(), ..report(0.010) }, steady] {
            gather(&mut all, next);
        }
        all
    }

    #[test]
    fn a_steady_run_goes_beside_the_free_one_and_judges_nothing() {
        let all = sitting();
        assert_eq!((all.len(), all[1].steady.is_none()), (2, true));
        assert_eq!(all[0].steady.as_ref().map(|r| r.pace), Some(Pace::Steady(60.0)));
        let alone = Report { steady: None, ..all[0].clone() };
        assert_eq!((all[0].go_ahead(), all[0].verdict()), (alone.go_ahead(), alone.verdict()));
        // Whatever stood in the text of a free run still does, in the same place.
        let (text, before) = (all[0].text(), alone.text());
        for line in before.lines() {
            assert!(text.lines().any(|l| l.starts_with(line)), "{line} is missing in:\n{text}");
        }
        let line = |start: &str| text.lines().find(|l| l.trim_start().starts_with(start)).unwrap().split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(line("Average"), "Average 50.0 fps 20.00 ms Average 40.0 fps 25.00 ms");
        assert_eq!(line("fire and steam"), "fire and steam 8.75 4.0 fire and steam 10.25");
        assert!(all[0].json().contains("\"steady\":{\"rate\":60,\"frames\":100,\"average_fps\":40.00") && alone.json().contains("\"steady\":null"));
    }

    #[test]
    fn a_summary_says_how_fast_each_run_was_and_what_took_how_long() {
        let text = summary(&sitting());
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 5, "{text}");
        assert!(lines[0].starts_with("Recommended  2560 x 1440, Vulkan on NVIDIA GeForce RTX 4060 Laptop GPU, go-ahead: no, over twice"), "{text}");
        assert!(lines[1].starts_with("Recommended  Free run    50.0 fps,  20.00 ms") && lines[1].contains("fire and steam 8.75, lens"), "{text}");
        assert!(lines[2].starts_with("Recommended  Steady 60   40.0 fps,  25.00 ms") && lines[2].contains("fire and steam 10.25, lens"), "{text}");
        assert!(lines[3].contains(", no window, "), "{text}");
        assert!(lines[4].starts_with("Minimum      Free run   100.0 fps") && lines[4].ends_with("this graphics card doesn't time its own work"), "{text}");
        // A picture of a window as wide as an HD screen shows them whole, even with letters half as large again.
        assert!(lines.iter().all(|line| line.len() <= 155), "{text}");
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
