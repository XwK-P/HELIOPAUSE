//! Draws a panel as a picture for a person to look at. It reads the same requests as the example `panel` and writes what the
//! panel shows after the last one as SVG:
//!
//! ```text
//! cargo run -p helio-ui-console --example picture < requests > out/panel.svg
//! ```
//!
//! The lettering needs the face B612, from `crates/helio-ui/fonts`, on the computer that shows the picture.

#[path = "../panel/requests.rs"]
mod requests;
mod svg;

use std::error::Error;
use std::io::{self, BufRead};

use requests::Desk;

fn main() -> Result<(), Box<dyn Error>> {
    let (mut desk, mut picture) = (Desk::default(), String::new());
    for line in io::stdin().lock().split(b'\n') {
        let (panel, _) = desk.carry_out(&line?)?;
        picture = svg::drawn(&panel.marks());
    }
    print!("{picture}");
    Ok(())
}
