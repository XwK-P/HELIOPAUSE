//! A console panel without a window, for the tests in `conformance/ground`. Its README.md says what the program understands
//! and answers: one JSON object per line, in both directions.

mod answers;
mod requests;

use std::io::{self, BufRead, Write};

use requests::Desk;
use serde_json::json;

fn main() -> io::Result<()> {
    let (mut input, mut output) = (io::stdin().lock(), io::stdout().lock());
    writeln!(output, "{}", json!({"protocol": "helio.panel.1"}))?;
    output.flush()?;
    let mut desk = Desk::default();
    let mut line = Vec::new();
    while input.read_until(b'\n', &mut line)? > 0 {
        let answer = match desk.carry_out(&line) {
            Ok((panel, command)) => answers::answer(panel, command),
            Err(why) => json!({"error": why}),
        };
        writeln!(output, "{answer}")?;
        output.flush()?;
        line.clear();
    }
    Ok(())
}
