//! Reads the requests and carries them out.

use helio_command::{ChannelId, Throw};
use helio_ui_console::{Channel, Instrument, Panel, Scale};
use helio_view::Unit;
use helio_view::console::{ConsoleView, Position, Reading};
use serde_json::{Map, Value};

/// The place of the one panel that is open.
#[derive(Default)]
pub struct Desk {
    panel: Option<Panel>,
}

impl Desk {
    /// Carries out a line. Gives the panel as it is then, and the command it sent.
    ///
    /// # Errors
    /// A sentence that says why the request can't be carried out. Nothing has changed then.
    pub fn carry_out(&mut self, line: &[u8]) -> Result<(&Panel, Option<Throw>), String> {
        let request = serde_json::from_slice(line).map_err(|e| format!("This line isn't JSON: {e}."))?;
        let mut request = Keys::of(request, "a request")?;
        let name = request.text("do")?;
        if name == "open" {
            let panel = open(request)?;
            return Ok((self.panel.insert(panel), None));
        }
        let panel = self.panel.as_mut();
        let is_open = || panel.ok_or_else(|| "No panel is open.".to_owned());
        let mut command = None;
        match name.as_str() {
            "view" => {
                let view = view(request)?;
                is_open()?.show(view)?;
            }
            "click" => {
                let at = request.pair("at")?;
                request.end()?;
                command = is_open()?.click(at);
            }
            "next" => {
                request.end()?;
                is_open()?.next();
            }
            "accept" => {
                request.end()?;
                command = is_open()?.accept();
            }
            _ => return Err(format!("There is no request {name}.")),
        }
        Ok((self.panel.as_ref().ok_or("No panel is open.")?, command))
    }
}

fn open(mut request: Keys) -> Result<Panel, String> {
    let (size, text) = (request.pixels("size")?, request.number("text")?);
    let channels = request.each("channels", channel)?;
    request.end()?;
    Panel::new(size, text, channels)
}

fn channel(mut keys: Keys) -> Result<Channel, String> {
    let (address, name) = (ChannelId::new(&keys.text("address")?), keys.text("name")?);
    let instrument = if keys.has("guarded") {
        Instrument::Switch { is_guarded: keys.flag("guarded")? }
    } else {
        Instrument::Gauge(Scale { unit: unit(&keys.text("unit")?)?, ends: keys.pair("scale")? })
    };
    keys.end()?;
    Ok(Channel { address, name, instrument })
}

fn unit(symbol: &str) -> Result<Unit, String> {
    Ok(match symbol {
        "Pa" => Unit::Pascal,
        "N" => Unit::Newton,
        "K" => Unit::Kelvin,
        "rad/s" => Unit::RadianPerSecond,
        "kg/s" => Unit::KilogramPerSecond,
        "" => Unit::Fraction,
        _ => return Err(format!("No gauge has the unit {symbol}.")),
    })
}

fn view(mut request: Keys) -> Result<ConsoleView, String> {
    let reading = |mut keys: Keys| {
        let channel = ChannelId::new(&keys.text("address")?);
        let live = if keys.is_null("value") { keys.take("value").map(|_| None)? } else { Some(keys.number("value")?) };
        let reading = Reading { channel, live, plan: keys.number("plan")?, band: keys.pair("band")? };
        keys.end().map(|()| reading)
    };
    let switch = |mut keys: Keys| {
        let position = Position { channel: ChannelId::new(&keys.text("address")?), on: keys.flag("on")? };
        keys.end().map(|()| position)
    };
    let view = ConsoleView { readings: request.each("readings", reading)?, switches: request.each("switches", switch)? };
    request.end().map(|()| view)
}

/// An object whose keys are taken one by one. What is left at the end is a key that nobody knows.
struct Keys {
    left: Map<String, Value>,
    what: &'static str,
}

impl Keys {
    fn of(value: Value, what: &'static str) -> Result<Keys, String> {
        match value {
            Value::Object(left) => Ok(Keys { left, what }),
            other => Err(format!("{other} isn't {what}, which is an object.")),
        }
    }

    fn end(self) -> Result<(), String> {
        self.left.keys().next().map_or(Ok(()), |key| Err(format!("{} has no key {key}.", self.what)))
    }

    fn has(&self, key: &str) -> bool {
        self.left.contains_key(key)
    }

    fn is_null(&self, key: &str) -> bool {
        self.left.get(key).is_some_and(Value::is_null)
    }

    fn take(&mut self, key: &str) -> Result<Value, String> {
        self.left.remove(key).ok_or_else(|| format!("{} needs the key {key}.", self.what))
    }

    /// The value of a key, if `read` takes it for what it should be.
    fn read<T>(&mut self, key: &str, wanted: &str, read: impl Fn(&Value) -> Option<T>) -> Result<T, String> {
        let value = self.take(key)?;
        read(&value).ok_or_else(|| format!("The key {key} takes {wanted}, not {value}."))
    }

    fn text(&mut self, key: &str) -> Result<String, String> {
        self.read(key, "a text", |v| v.as_str().map(str::to_owned))
    }

    fn flag(&mut self, key: &str) -> Result<bool, String> {
        self.read(key, "true or false", Value::as_bool)
    }

    fn number(&mut self, key: &str) -> Result<f64, String> {
        self.read(key, "a number", Value::as_f64)
    }

    fn pair(&mut self, key: &str) -> Result<[f64; 2], String> {
        self.read(key, "two numbers", |v| match v.as_array()?.as_slice() {
            [a, b] => Some([a.as_f64()?, b.as_f64()?]),
            _ => None,
        })
    }

    fn pixels(&mut self, key: &str) -> Result<[u32; 2], String> {
        let side = |v: &Value| u32::try_from(v.as_u64()?).ok().filter(|side| *side > 0);
        self.read(key, "a width and a height in whole pixels", |v| match v.as_array()?.as_slice() {
            [a, b] => Some([side(a)?, side(b)?]),
            _ => None,
        })
    }

    /// Reads each object of a list.
    fn each<T>(&mut self, key: &'static str, read: impl Fn(Keys) -> Result<T, String>) -> Result<Vec<T>, String> {
        let list = self.read(key, "a list", |v| v.as_array().cloned())?;
        list.into_iter().map(|value| read(Keys::of(value, "a channel")?)).collect()
    }
}
