//! What a benchmark found, for a person and for a program.

use std::fmt::Write;

use super::Sample;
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

/// One of X-03's pass marks (docs/tech/09).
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goal {
    pub fps: f64,
    pub name: &'static str,
}

/// The Minimum budget, 33.3 ms, and one and a half times that.
pub const GOALS: [Goal; 2] = [Goal { fps: 30.0, name: "Goal" }, Goal { fps: 20.0, name: "Go-ahead (X-03)" }];

#[derive(Clone, Debug)]
pub struct Report {
    pub build: String,
    pub machine: Machine,
    pub quality: String,
    pub size: [u32; 2],
    pub window: [u32; 2],
    pub vsync: bool,
    pub frames: Summary,
    /// Processor time outside and inside our renderer, average ms.
    pub host_ms: f64,
    pub renderer_ms: f64,
    /// Empty if the graphics card can't time its own work.
    pub passes: Vec<PassTime>,
    /// Bytes, if the system tells.
    pub peak_memory: Option<u64>,
    pub shots: Vec<(&'static str, Summary)>,
}

/// The rows of docs/tech/03, section 11, at Minimum, ms. X-03 allows each pass twice its row.
fn budget(pass: &str) -> Option<f64> {
    Some(match pass {
        "shadows" => 2.5,
        "solids" | "surfaces" => 4.0,
        "jet" | "steam" | "steam light" | "steam air" => 3.5,
        "averaging" | "lens" => 2.5,
        "interface" => 1.0,
        _ => return None,
    })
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
            build: String::new(),
            machine: Machine::default(),
            quality: String::new(),
            size: super::SIZE,
            window: [0, 0],
            vsync: false,
            frames,
            host_ms: mean_ms(|s| s.host),
            renderer_ms: mean_ms(|s| s.renderer),
            passes: vec![],
            peak_memory: None,
            shots: shots.collect(),
        })
    }

    /// The few lines worth showing on a card.
    pub fn card(&self) -> Card {
        let f = &self.frames;
        let goal = |g: Goal| format!("{}: {:.0} - {}", g.name, g.fps, if self.meets(g) { "yes" } else { "no" });
        let slowest = self.passes.iter().max_by(|a, b| a.average.total_cmp(&b.average));
        Card {
            verdict: self.verdict(),
            average: format!("{:.1} frames a second", f.average_fps()),
            low: format!("{:.1} in the slowest hundredth     longest frame {:.0} ms", f.low_fps(), f.longest_ms),
            goals: GOALS.map(goal).join("      "),
            slowest: slowest.map_or("The graphics card didn't time its own passes".into(), |p| {
                format!("Most of the graphics card's time: {}, {:.1} ms a frame", p.name, p.average)
            }),
        }
    }

    pub fn meets(&self, goal: Goal) -> bool {
        self.frames.average_fps() >= goal.fps
    }

    /// The passes over twice their budget row.
    pub fn slow_passes(&self) -> impl Iterator<Item = &PassTime> {
        self.passes.iter().filter(|p| budget(&p.name).is_some_and(|b| p.average > 2.0 * b))
    }

    /// One plain sentence.
    pub fn verdict(&self) -> String {
        if self.machine.software {
            return "Drawn without a graphics card: these numbers say nothing about a real one.".into();
        }
        let slow: Vec<_> = self.slow_passes().map(|p| p.name.as_str()).collect();
        let passes = if slow.is_empty() { String::new() } else { format!(" Over twice their budget: {}.", slow.join(", ")) };
        let speed = if self.meets(GOALS[0]) {
            "Reaches the goal of 30 frames a second."
        } else if self.meets(GOALS[1]) {
            "Below the goal of 30, above the 20 needed to go ahead."
        } else {
            "Too slow: below the 20 frames a second needed to go ahead."
        };
        format!("{speed}{passes}")
    }

    pub fn text(&self) -> String {
        let mut t = String::new();
        let f = &self.frames;
        let _ = writeln!(t, "HELIOPAUSE benchmark (X-03), build {}", self.build);
        let _ = writeln!(t, "{}", self.verdict());
        let _ = writeln!(t, "\nAverage        {:6.1} fps  {:6.2} ms", f.average_fps(), f.average_ms);
        let _ = writeln!(t, "1% low         {:6.1} fps  {:6.2} ms", f.low_fps(), f.worst_percent_ms);
        let _ = writeln!(t, "Median                     {:6.2} ms", f.median_ms);
        let _ = writeln!(t, "Longest frame              {:6.2} ms   of {} frames", f.longest_ms, f.frames);
        for goal in GOALS {
            let _ = writeln!(t, "{:<16} {:4.0} fps  {}", goal.name, goal.fps, if self.meets(goal) { "yes" } else { "no" });
        }
        let _ = writeln!(
            t,
            "\nPicture        {} x {} inside, window {} x {}, {} settings, vsync {}",
            self.size[0],
            self.size[1],
            self.window[0],
            self.window[1],
            self.quality,
            if self.vsync { "on" } else { "off" }
        );
        let m = &self.machine;
        let _ = writeln!(t, "Computer       {}\nGraphics       {} ({}) {}", m.system, m.graphics, m.interface, m.driver);
        if let Some(bytes) = self.peak_memory {
            let _ = writeln!(t, "Peak memory    {:.2} GB", bytes as f64 / 1e9);
        }
        let _ =
            writeln!(t, "\nProcessor per frame: our renderer {:.2} ms, everything else (engine, input, simulation) {:.2} ms", self.renderer_ms, self.host_ms);
        if self.passes.is_empty() {
            let _ = writeln!(t, "Graphics per pass: this graphics card or browser doesn't time its own work");
        } else {
            let _ = writeln!(t, "Graphics per frame, ms         average   worst   limit");
            for p in &self.passes {
                let limit = budget(&p.name).map_or(String::new(), |b| format!("{:7.1}", 2.0 * b));
                let _ = writeln!(t, "  {:<26} {:9.2} {:7.2} {limit}", p.name, p.average, p.worst);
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
        let shots: Vec<_> = self
            .shots
            .iter()
            .map(|(name, s)| format!("{{\"camera\":{},\"fps\":{:.2},\"low_fps\":{:.2},\"frames\":{}}}", quoted(name), s.average_fps(), s.low_fps(), s.frames))
            .collect();
        format!(
            "{{\"schema\":\"heliopause.benchmark.1\",\"build\":{},\"system\":{},\"graphics\":{},\"interface\":{},\"driver\":{},\"software\":{},\"quality\":{},\
             \"size\":[{},{}],\"window\":[{},{}],\"vsync\":{},\"frames\":{},\"average_fps\":{:.2},\"low_fps\":{:.2},\"average_ms\":{:.3},\"median_ms\":{:.3},\
             \"worst_percent_ms\":{:.3},\"longest_ms\":{:.3},\"renderer_cpu_ms\":{:.3},\"host_cpu_ms\":{:.3},\"peak_memory_bytes\":{},\"meets_30\":{},\"meets_20\":{},\
             \"passes\":[{}],\"cameras\":[{}]}}\n",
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
            self.vsync,
            f.frames,
            f.average_fps(),
            f.low_fps(),
            f.average_ms,
            f.median_ms,
            f.worst_percent_ms,
            f.longest_ms,
            self.renderer_ms,
            self.host_ms,
            self.peak_memory.map_or("null".into(), |b| b.to_string()),
            self.meets(GOALS[0]),
            self.meets(GOALS[1]),
            passes.join(","),
            shots.join(","),
        )
    }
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
    fn a_software_driver_gets_no_verdict() {
        let mut r = report(0.030);
        r.machine.software = true;
        assert!(r.verdict().contains("without a graphics card"));
    }

    #[test]
    fn slow_passes_are_named() {
        let mut r = report(0.030);
        r.passes = vec![PassTime { name: "jet".into(), average: 7.5, worst: 9.0 }, PassTime { name: "steam".into(), average: 6.5, worst: 9.0 }];
        assert!(r.verdict().ends_with("Over twice their budget: jet."));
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
