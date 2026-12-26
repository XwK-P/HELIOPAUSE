//! Real agencies, companies and programs, which the game doesn't show (docs/design/game-design-document.md, section 9.7).
//! Names that are also ordinary words or places in the sky, such as Mercury, Apollo or Electron, stand here only in a
//! form that can't be mistaken.

const NAMES: [&str; 78] = [
    "NASA",
    "ESA",
    "JAXA",
    "ISRO",
    "CNSA",
    "CNES",
    "DLR",
    "Roscosmos",
    "Interkosmos",
    "NOAA",
    "Jet Propulsion Laboratory",
    "SpaceX",
    "Blue Origin",
    "Rocket Lab",
    "United Launch Alliance",
    "Arianespace",
    "ArianeGroup",
    "Boeing",
    "Lockheed",
    "Martin Marietta",
    "Northrop",
    "Grumman",
    "McDonnell Douglas",
    "Rockwell",
    "Rocketdyne",
    "Aerojet",
    "Pratt & Whitney",
    "Convair",
    "Raytheon",
    "Airbus",
    "Thales Alenia",
    "Energomash",
    "Roskosmos",
    "Virgin Galactic",
    "Virgin Orbit",
    "Sierra Nevada Corporation",
    "Sierra Space",
    "Firefly Aerospace",
    "Relativity Space",
    "Axiom Space",
    "Bigelow",
    "Stoke Space",
    "Kerbal",
    "Project Mercury",
    "Project Gemini",
    "Project Apollo",
    "Apollo program",
    "Apollo 11",
    "Artemis program",
    "Artemis I",
    "Mercury-Redstone",
    "Mercury-Atlas",
    "Saturn V",
    "Saturn IB",
    "Falcon 9",
    "Falcon Heavy",
    "Crew Dragon",
    "Starlink",
    "Starliner",
    "New Glenn",
    "New Shepard",
    "Soyuz",
    "Sputnik",
    "Vostok",
    "Voskhod",
    "Long March",
    "Shenzhou",
    "Tiangong",
    "Ariane",
    "Space Shuttle",
    "Space Launch System",
    "Skylab",
    "International Space Station",
    "Voyager 1",
    "Voyager 2",
    "RS-25",
    "RL10",
    "RL 10",
];

/// Real names that stand in a text as words of their own, whatever parts their words. Capitals make no difference, but a
/// name of three letters counts only in capitals, because it can be a word in another language.
pub fn found(text: &str) -> Vec<&'static str> {
    let text = spaced(text, |c| "-_/‐‑–".contains(c));
    let lower = text.to_lowercase();
    let there = |name: &str| if name.len() == 3 { word(&text, name) } else { word(&lower, &spaced(name, |c| c == '-').to_lowercase()) };
    NAMES.iter().copied().filter(|name| there(name)).collect()
}

/// The same in the name of a file or a key, which is never in another language.
pub fn in_path(path: &str) -> Vec<&'static str> {
    found(&spaced(&path.to_uppercase(), |c| !c.is_alphanumeric()))
}

/// The text with one space for whatever parts its words.
fn spaced(text: &str, parts: fn(char) -> bool) -> String {
    text.split(|c: char| c.is_whitespace() || parts(c)).filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ")
}

fn word(text: &str, name: &str) -> bool {
    text.match_indices(name).any(|(i, _)| {
        let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
        edge(text[..i].chars().next_back()) && edge(text[i + name.len()..].chars().next())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_a_real_name_from_a_word_that_holds_it() {
        assert_eq!(found("Built by spacex, not for Nasa."), ["NASA", "SpaceX"]);
        assert!(found("Nasal, Mesa, the planet Mercury, a long marching order, RS-250").is_empty());
        assert_eq!(found("The Space\nShuttle, a Saturn-V and an RL-10"), ["Saturn V", "Space Shuttle", "RL 10"]);
        assert!(found("Toda esa energía se pierde").is_empty());
        assert_eq!(found("Launched by ESA."), ["ESA"]);
        assert!(found("The sky was blue. Origin unknown.").is_empty());
        assert_eq!(in_path("families/saturn_v/nasa.toml"), ["NASA", "Saturn V"]);
        assert!(in_path("bodies/saturn/view.toml").is_empty());
    }
}
