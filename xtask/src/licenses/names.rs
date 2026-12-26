//! Real agencies, companies and programs, which the game doesn't show (docs/design/game-design-document.md, section 9.7).
//! Names that are also ordinary words or places in the sky, such as Mercury, Apollo or Electron, stand here only in a
//! form that can't be mistaken.

const NAMES: [&str; 77] = [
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
];

/// Real names that stand in a text as words of their own. Names in capitals count only in capitals.
pub fn found(text: &str) -> Vec<&'static str> {
    let lower = text.to_lowercase();
    NAMES.iter().copied().filter(|name| if name.chars().any(char::is_lowercase) { word(&lower, &name.to_lowercase()) } else { word(text, name) }).collect()
}

/// The same in the name of a file, where `_` and `-` part words.
pub fn in_path(path: &str) -> Vec<&'static str> {
    let plain = |s: &str| s.to_lowercase().replace(|c: char| !c.is_alphanumeric(), " ");
    let path = plain(path);
    NAMES.iter().copied().filter(|name| word(&path, &plain(name))).collect()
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
        assert_eq!(found("Built by spacex, not for NASA."), ["NASA", "SpaceX"]);
        assert!(found("Nasal, Mesa, the planet Mercury, a long marching order, RS-250").is_empty());
        assert_eq!(in_path("families/saturn_v/nasa.toml"), ["NASA", "Saturn V"]);
        assert!(in_path("bodies/saturn/view.toml").is_empty());
    }
}
