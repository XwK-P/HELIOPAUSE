pub struct Args {
    pub out: String,
    /// One, or several for the same moment.
    pub cameras: Vec<String>,
    pub size: [u32; 2],
    pub at: f64,
    pub from: f64,
    pub fps: f64,
    /// Save every so many steps. 0 saves only the last.
    pub every: i64,
    /// Frames drawn before a single picture, so that it settles.
    pub settle: i64,
    pub chamber: f64,
    /// Length of a simulated test, s. 0 holds the engine at `chamber` instead.
    pub firing: f64,
    /// Exposures held by hand, one picture for each. None: the eye's own.
    pub exposures: Vec<f64>,
    /// Stops brighter or darker than the eye's own exposure.
    pub bias: f32,
    pub quality: helio_render::Quality,
    /// How far each part of the eye adapts by itself; the game's own if not given.
    pub local_eye: Option<f32>,
}

impl Args {
    pub fn from_env() -> Args {
        let mut a = Args {
            out: "out/shot.png".into(),
            cameras: vec!["hero".into()],
            size: [1280, 720],
            at: 0.0,
            from: f64::NAN,
            fps: 30.0,
            every: 0,
            settle: 8,
            chamber: 1.0,
            firing: 0.0,
            exposures: vec![],
            bias: 0.0,
            quality: helio_render::Quality::CHECK,
            local_eye: None,
        };
        let mut words = std::env::args().skip(1);
        while let Some(flag) = words.next() {
            let value = words.next().unwrap_or_else(|| panic!("{flag} needs a value"));
            let number = || value.parse::<f64>().unwrap_or_else(|_| panic!("{flag}: {value} is not a number"));
            match flag.as_str() {
                "--out" => a.out = value,
                "--camera" => a.cameras = value.split(',').map(String::from).collect(),
                "--size" => {
                    let (w, h) = value.split_once('x').expect("--size takes WIDTHxHEIGHT");
                    a.size = [w, h].map(|n| n.parse().expect("--size takes WIDTHxHEIGHT"));
                }
                "--at" => a.at = number(),
                "--from" => a.from = number(),
                "--fps" => a.fps = number(),
                "--every" => a.every = number() as i64,
                "--settle" => a.settle = number() as i64,
                "--firing" => a.firing = number(),
                "--chamber" => a.chamber = number(),
                "--exposure" => {
                    a.exposures = value.split(',').map(|e| e.parse().expect("--exposure takes numbers with commas between")).collect();
                }
                "--quality" => {
                    a.quality = match value.as_str() {
                        "check" => helio_render::Quality::CHECK,
                        name => helio_render::QUALITIES.iter().find(|q| q.0.eq_ignore_ascii_case(name)).expect("--quality takes check or a name in the menu").1,
                    }
                }
                "--bias" => a.bias = number() as f32,
                "--local-eye" => a.local_eye = Some(number() as f32),
                "--sweeps" => a.quality.steam.light_sweeps = number() as u32,
                _ => panic!("unknown option {flag}"),
            }
        }
        if a.from.is_nan() {
            a.from = a.at - a.settle as f64 / a.fps;
        }
        a
    }
}
