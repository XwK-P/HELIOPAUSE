//! What can be asked for on the command line.

use helio_render::QUALITIES;

pub const HELP: &str = "\
heliopause [options]

  --windowed             a window instead of the whole screen
  --window 1280x720      the window's size (implies --windowed)
  --inside 1280x720      the size the picture is drawn at, for tests; the menu offers the usual ones
  --shot 1..7            start with this camera
  --fire                 arm and fire without being asked
  --hide                 start without the interface
  --silent               start with the sound off; M turns it on
  --take                 play the 24-second take \"Three seconds\", then hand over the controls
  --take-c               the same, but never leave the observation point
  --save-frames FOLDER   with a take: save every picture at a fixed 30 a second, slowly, then quit
  --record FOLDER        with a take: play it live, save what is on the screen 30 times a second, then quit
                         The folder of either may not hold another take
  --no-window            with a recorded take or the benchmark: draw into memory, 1920x1080 or as --window says,
                         which works while the computer's screen is locked
  --benchmark            run the benchmark at Minimum and 1920x1080 (X-03), then once more with the work that a picture has
                         at a steady 60 a second, save the results, and quit
  --benchmark-both       the same at Recommended and 2560x1440 (X-14) and at Minimum. WGPU_BACKEND=vulkan or dx12 in the
                         environment chooses how Windows talks to the graphics card
  --benchmark-ultra      the same at Ultra and 2560x1440, after those of --benchmark-both if both are asked for
  --reduced-motion       a camera that stays put, and a short fade in place of the take's push
  --reduced-flash        brightness on the screen rises slowly, never at once
  --quality NAME         minimum, recommended, high or ultra; the menu offers the same. A benchmark takes its own
  --quick                coarse steam and shadows, for checks without a graphics card
  --out FOLDER           where results go, instead of Documents/HELIOPAUSE
  --seed N               another night: its gusts, flicker and instrument noise
  --help                 this list
";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TakeChoice {
    Push,
    StayAtC,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    pub help: bool,
    pub window: Option<[u32; 2]>,
    pub inside: Option<[u32; 2]>,
    pub shot: usize,
    pub fire: bool,
    pub hide: bool,
    pub silent: bool,
    pub take: Option<TakeChoice>,
    pub save_frames: Option<String>,
    pub record: Option<String>,
    pub no_window: bool,
    pub benchmark: bool,
    /// The benchmark at Recommended and at Minimum.
    pub benchmark_both: bool,
    pub benchmark_ultra: bool,
    pub reduced_motion: bool,
    pub reduced_flash: bool,
    /// Its place in `QUALITIES`.
    pub quality: usize,
    pub quick: bool,
    pub out: Option<String>,
    pub seed: u64,
}

impl Default for Options {
    fn default() -> Options {
        Options {
            help: false,
            window: None,
            inside: None,
            shot: 0,
            fire: false,
            hide: false,
            silent: false,
            take: None,
            save_frames: None,
            record: None,
            no_window: false,
            benchmark: false,
            benchmark_both: false,
            benchmark_ultra: false,
            reduced_motion: false,
            reduced_flash: false,
            quality: 0,
            quick: false,
            out: None,
            seed: helio_session::USUAL_NIGHT,
        }
    }
}

const WINDOW: [u32; 2] = [1600, 900];

impl Options {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Options, String> {
        let mut o = Options::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let mut value = || args.next().ok_or(format!("{arg} needs a value"));
            match arg.as_str() {
                "--help" | "-h" => o.help = true,
                "--windowed" => o.window = o.window.or(Some(WINDOW)),
                "--window" => o.window = Some(size(&value()?)?),
                "--inside" => o.inside = Some(size(&value()?)?),
                "--shot" => o.shot = number::<usize>(&value()?)?.saturating_sub(1),
                "--fire" => o.fire = true,
                "--hide" => o.hide = true,
                "--silent" => o.silent = true,
                "--take" => o.take = Some(TakeChoice::Push),
                "--take-c" => o.take = Some(TakeChoice::StayAtC),
                "--save-frames" => o.save_frames = Some(value()?),
                "--record" => o.record = Some(value()?),
                "--no-window" => o.no_window = true,
                "--benchmark" => o.benchmark = true,
                "--benchmark-both" => (o.benchmark, o.benchmark_both) = (true, true),
                "--benchmark-ultra" => (o.benchmark, o.benchmark_ultra) = (true, true),
                "--reduced-motion" => o.reduced_motion = true,
                "--reduced-flash" => o.reduced_flash = true,
                "--quality" => o.quality = quality(&value()?)?,
                "--quick" => o.quick = true,
                "--out" => o.out = Some(value()?),
                "--seed" => o.seed = number(&value()?)?,
                _ => return Err(format!("unknown option {arg}")),
            }
        }
        if o.recorded().is_some() && o.take.is_none() {
            return Err("--save-frames and --record need --take or --take-c".into());
        }
        if o.no_window && !o.benchmark && o.recorded().is_none() {
            return Err("--no-window shows nothing: it needs --benchmark, --record or --save-frames".into());
        }
        Ok(o)
    }

    /// Where the pictures of the take go, if they are saved at all.
    pub fn recorded(&self) -> Option<&str> {
        self.save_frames.as_deref().or(self.record.as_deref())
    }
}

fn number<T: std::str::FromStr>(s: &str) -> Result<T, String> {
    s.parse().map_err(|_| format!("{s} is not a number"))
}

fn quality(s: &str) -> Result<usize, String> {
    QUALITIES.iter().position(|(name, _)| name.eq_ignore_ascii_case(s)).ok_or(format!("{s} is not minimum, recommended, high or ultra"))
}

fn size(s: &str) -> Result<[u32; 2], String> {
    let (w, h) = s.split_once('x').ok_or(format!("{s} is not a size such as 1280x720"))?;
    Ok([number(w)?, number(h)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(line: &str) -> Result<Options, String> {
        Options::parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn reads_options() {
        let o = parse("--window 1280x720 --shot 3 --fire --silent").unwrap();
        assert_eq!((o.window, o.shot, o.fire, o.silent), (Some([1280, 720]), 2, true, true));
        assert_eq!(parse("--windowed").unwrap().window, Some(WINDOW));
        assert!(parse("--help").unwrap().help && parse("-h").unwrap().help && !o.help);
        assert_eq!((parse("--quality high").unwrap().quality, parse("--fire").unwrap().quality), (2, 0));
        assert!(parse("--quality best").is_err());
        assert!(parse("--window 12").is_err());
        assert!(parse("--sideways").is_err());
        assert!(parse("--save-frames out").is_err());
        assert!(parse("--no-window --take").is_err());
        assert!(parse("--no-window --benchmark").unwrap().no_window);
    }
}
