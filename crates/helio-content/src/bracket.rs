//! The names of what a bracket can stand around (docs/design/teaching/04, section 4.3). A file of steps names these and no others,
//! and every page says where the one of a name is drawn.

use alloc::string::String;

use helio_record::ChannelId;

use crate::acts::Spot;

macro_rules! marks {
    ($($(#[$note:meta])* $name:ident = $id:literal,)*) => {
        #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Mark {
            $($(#[$note])* $name,)*
            /// The strip of a channel.
            Strip(ChannelId),
            Gauge(ChannelId),
            /// The name of the place in the frame, which leads there. A step has it under `leads`.
            Place(Spot),
        }

        impl Mark {
            /// Those without a channel or a place.
            pub const PLAIN: &[Mark] = &[$(Mark::$name,)*];

            fn plain_id(&self) -> Option<&'static str> {
                match self {
                    $(Mark::$name => Some($id),)*
                    _ => None,
                }
            }
        }
    };
}

marks! {
    /// Marked over the world.
    Stand = "view.stand",
    Engine = "view.engine",
    /// Its mark on the strip, or its rows on the panel of the gate where there is no strip.
    Call = "call",
    /// The mark of the hand on a control that the player holds.
    Hand = "hand",
    GateGuard = "gate.guard",
    GateSwitch = "gate.switch",
    StopTest = "stop-test",
    StartGuard = "start.guard",
    /// The panel of the result.
    Result = "result",
    OpenPage = "result.open-page",
    Alert = "frame.alert",
    Clock = "frame.clock",
    RunAhead = "frame.run-ahead",
}

impl Mark {
    /// From the `at` of a step.
    pub fn from_id(id: &str) -> Option<Mark> {
        if let Some(plain) = Mark::PLAIN.iter().find(|mark| mark.plain_id() == Some(id)) {
            return Some(plain.clone());
        }
        let channel = |rest: &str| (!rest.is_empty()).then(|| ChannelId::new(rest));
        match id.split_once('.')? {
            ("strip", rest) => channel(rest).map(Mark::Strip),
            ("gauge", rest) => channel(rest).map(Mark::Gauge),
            _ => None,
        }
    }

    pub fn id(&self) -> String {
        match self {
            Mark::Strip(channel) => alloc::format!("strip.{channel}"),
            Mark::Gauge(channel) => alloc::format!("gauge.{channel}"),
            Mark::Place(spot) => spot.id().into(),
            plain => plain.plain_id().unwrap_or_default().into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_leads_back_to_its_mark() {
        let channel = ChannelId::new("oxygen.level");
        for mark in Mark::PLAIN.iter().cloned().chain([Mark::Strip(channel.clone()), Mark::Gauge(channel)]) {
            assert_eq!(Mark::from_id(&mark.id()), Some(mark));
        }
        for wrong in ["gauge.", "strip", "view.moon", "frame", ""] {
            assert_eq!(Mark::from_id(wrong), None, "{wrong}");
        }
    }
}
