pub struct Args {
    pub out: String,
    pub camera: String,
    pub size: [u32; 2],
    pub at: f64,
    pub from: f64,
    pub fps: f64,
    /// Save every so many steps. 0 saves only the last.
    pub every: i64,
    /// Frames drawn before a single picture, so that it settles.
    pub settle: i64,
    pub chamber: f64,
    /// When the engine starts and stops, s. Without them it burns all the time.
    pub fire_at: f64,
    pub cutoff_at: f64,
    /// Stops brighter or darker than the automatic exposure.
    pub bias: f32,
    pub quality: helio_render::Quality,
}

impl Args {
    pub fn from_env() -> Args {
        let mut a = Args { out: "out/shot.png".into(), camera: "hero".into(), size: [1280, 720], at: 0.0, from: f64::NAN, fps: 30.0, every: 0, settle: 8, chamber: 1.0, fire_at: f64::NEG_INFINITY, cutoff_at: f64::INFINITY, bias: 0.0, quality: helio_render::Quality::CHECK };
        let mut words = std::env::args().skip(1);
        while let Some(flag) = words.next() {
            let value = words.next().unwrap_or_else(|| panic!("{flag} needs a value"));
            let number = || value.parse::<f64>().unwrap_or_else(|_| panic!("{flag}: {value} is not a number"));
            match flag.as_str() {
                "--out" => a.out = value,
                "--camera" => a.camera = value,
                "--size" => {
                    let (w, h) = value.split_once('x').expect("--size takes WIDTHxHEIGHT");
                    a.size = [w, h].map(|n| n.parse().expect("--size takes WIDTHxHEIGHT"));
                }
                "--at" => a.at = number(),
                "--from" => a.from = number(),
                "--fps" => a.fps = number(),
                "--every" => a.every = number() as i64,
                "--settle" => a.settle = number() as i64,
                "--chamber" => a.chamber = number(),
                "--fire-at" => a.fire_at = number(),
                "--cutoff-at" => a.cutoff_at = number(),
                "--quality" => a.quality = match value.as_str() {
                    "check" => helio_render::Quality::CHECK,
                    "minimum" => helio_render::Quality::MINIMUM,
                    _ => panic!("--quality takes check or minimum"),
                },
                "--bias" => a.bias = number() as f32,
                _ => panic!("unknown option {flag}"),
            }
        }
        if a.from.is_nan() {
            a.from = a.at - a.settle as f64 / a.fps;
        }
        a
    }
}
