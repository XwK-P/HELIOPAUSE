//! The words spoken on the control room's loop.

use alloc::format;
use alloc::string::String;
use helio_command::night::CutoffCause;
use helio_view::night::{Callout, Speaker};
use helio_world::{Line, Said};

pub fn callout(said: &Said) -> Callout {
    Callout { number: said.number, at: said.at, speaker: Speaker::TestConductor, line: words(said.line) }
}

fn words(line: Line) -> String {
    let fixed = match line {
        Line::StandClear => "All personnel stand clear.",
        Line::RecordersOn => "Recorders on.",
        Line::Number(3) => "Three.",
        Line::Number(2) => "Two.",
        Line::Number(1) => "One.",
        Line::Number(n) => return format!("{}.", number(n as u32)),
        Line::Ignition => "Ignition.",
        Line::Mainstage => "Mainstage.",
        Line::Shutdown => "Shutdown.",
        Line::Stopped => "Test stopped.",
        Line::Result { seconds, cause, good } => {
            let unit = if seconds == 1 { "second" } else { "seconds" };
            let praise = if good { " Good test." } else { "" };
            return format!("Shutdown at {} {unit}.{} All channels recorded.{praise}", number(seconds), fault(cause));
        }
    };
    String::from(fixed)
}

fn fault(cause: CutoffCause) -> &'static str {
    match cause {
        CutoffCause::Commanded | CutoffCause::PlannedDuration => "",
        CutoffCause::NoIgnition => " No ignition.",
        CutoffCause::SlowStart => " Thrust was slow to build.",
        CutoffCause::ChamberPressureHigh => " Chamber pressure high.",
        CutoffCause::ChamberPressureLow => " Chamber pressure low.",
        CutoffCause::WallTooHot => " Chamber wall too hot.",
        CutoffCause::PropellantLow => " Propellant low.",
    }
}

/// Whole numbers up to 199 in words.
fn number(n: u32) -> String {
    const SMALL: [&str; 20] = [
        "zero",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
    ];
    const TENS: [&str; 10] = ["", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    match n {
        0..20 => String::from(SMALL[n as usize]),
        20..100 if n.is_multiple_of(10) => String::from(TENS[(n / 10) as usize]),
        20..100 => format!("{}-{}", TENS[(n / 10) as usize], SMALL[(n % 10) as usize]),
        100 => String::from("one hundred"),
        101..200 => format!("one hundred and {}", number(n - 100)),
        _ => format!("{n}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_result_reads_as_the_direction_writes_it() {
        let line = |seconds, cause, good| words(Line::Result { seconds, cause, good });
        assert_eq!(line(14, CutoffCause::PlannedDuration, true), "Shutdown at fourteen seconds. All channels recorded. Good test.");
        assert_eq!(line(1, CutoffCause::NoIgnition, false), "Shutdown at one second. No ignition. All channels recorded.");
        assert_eq!(line(45, CutoffCause::Commanded, true), "Shutdown at forty-five seconds. All channels recorded. Good test.");
        assert_eq!(number(119), "one hundred and nineteen");
    }
}
