//! The facts that the guided steps and the log of a sitting know (docs/design/teaching/02-guided-steps.md, section 2.3). The list
//! is short on purpose, and frozen: a file of steps may name these and no others.

use alloc::string::String;

/// Where the program has a fact from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Known {
    /// The core never hears of it.
    Screen,
    /// The run or its gate.
    Run,
    Events,
    /// The state of the test, or of the Console.
    Test,
    Jobs,
    Record,
    Driver,
    Command,
}

macro_rules! facts {
    ($(#[$about:meta])* $name:ident { $($(#[$note:meta])* $fact:ident = ($id:literal, $known:ident $(, $act:ident)?),)* }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum $name {
            $($(#[$note])* $fact,)*
        }

        impl $name {
            pub const ALL: &[$name] = &[$($name::$fact,)*];

            /// As the files write it.
            pub fn id(self) -> &'static str {
                match self { $($name::$fact => $id,)* }
            }

            pub fn from_id(id: &str) -> Option<$name> {
                $name::ALL.iter().copied().find(|fact| fact.id() == id)
            }

            pub fn known_from(self) -> Known {
                match self { $($name::$fact => Known::$known,)* }
            }

            /// Whether the player does it. A sentence of the glossary stays until their next act.
            pub fn is_act(self) -> bool {
                match self { $($name::$fact => facts!(@ $($act)?),)* }
            }
        }
    };
    (@ act) => { true };
    (@) => { false };
}

facts! {
    /// What holds for a while.
    Holds {
        AtObservationPoint = ("at-observation-point", Screen),
        AtEngine = ("at-engine", Screen),
        AtConsole = ("at-console", Screen),
        AtBench = ("at-bench", Screen),
        AtRecord = ("at-record", Screen),
        AtManifest = ("at-manifest", Screen),
        /// A run has begun and isn't being stopped, and its go gate hasn't been answered.
        RunWaits = ("run-waits", Run),
        /// The run waits, and the go gate hasn't opened yet.
        GateShut = ("gate-shut", Run),
        /// The run waits, the gate doesn't read go, and 60 s have passed since it should have opened.
        GateLate = ("gate-late", Run),
        InHand = ("in-hand", Run),
        /// The run waits, and the go gate is open and reads go.
        GateGo = ("gate-go", Run),
        GuardUp = ("guard-up", Screen),
        /// From the go until the engine has stopped, or until it is clear that it never lit.
        Firing = ("firing", Events),
        /// From 8 s after the engine lit until it is ordered to stop or stops.
        Burning = ("burning", Events),
        /// No test runs, and none is being got ready.
        NoTest = ("no-test", Test),
        CrewAtWork = ("crew-at-work", Jobs),
        CanStart = ("can-start", Run),
        /// The clock stands and the player didn't pause it.
        ClockHeld = ("clock-held", Driver),
        /// A test in which the engine lit has ended, and the player hasn't been at the Console since.
        ResultUnseen = ("result-unseen", Screen),
        ResultInView = ("result-in-view", Screen),
        /// The panel of the result shows a Call with what happened and the gap.
        GapInView = ("gap-in-view", Screen),
        /// Also when that firing was taken back.
        LitOnce = ("lit-once", Events),
        EngineWhole = ("engine-whole", Record),
        /// A loss that the player has neither kept nor gone back from.
        LossWaits = ("loss-waits", Events),
        EngineBroken = ("engine-broken", Record),
        TraceReady = ("trace-ready", Record),
        StartInView = ("start-in-view", Screen),
        PastLimit = ("past-limit", Screen),
        NewDraft = ("new-draft", Screen),
        LossPage = ("loss-page", Screen),
        HeritagePage = ("heritage-page", Screen),
    }
}

facts! {
    /// What happens at a moment.
    Happens {
        Begun = ("begun", Events, act),
        Went = ("went", Screen, act),
        ToTheStand = ("to-the-stand", Screen, act),
        Selected = ("selected", Screen, act),
        CloseUp = ("close-up", Screen, act),
        CallMoved = ("call-moved", Screen, act),
        GuardLifted = ("guard-lifted", Screen, act),
        CountStarted = ("count-started", Command, act),
        Go = ("go", Command, act),
        /// Also when its time ran out. Then it is no act.
        NoGo = ("no-go", Command, act),
        ControlTaken = ("control-taken", Command, act),
        ControlMoved = ("control-moved", Command, act),
        ControlReturned = ("control-returned", Command, act),
        TestStopped = ("test-stopped", Command, act),
        EngineLit = ("engine-lit", Events),
        EngineStopped = ("engine-stopped", Events),
        DidNotLight = ("did-not-light", Events),
        LimitLit = ("limit-lit", Test),
        UnitLost = ("unit-lost", Events),
        TestEnded = ("test-ended", Events),
        /// Also when the World kept it by itself. Then it is no act.
        ResultKept = ("result-kept", Command, act),
        ResultUndone = ("result-undone", Command, act),
        ResultClosed = ("result-closed", Screen, act),
        RanAhead = ("ran-ahead", Driver, act),
        /// Also when something stopped the clock. Then it is no act.
        ClockSet = ("clock-set", Driver, act),
        ValueChanged = ("value-changed", Screen, act),
        TraceOpened = ("trace-opened", Screen, act),
        Why = ("why", Screen, act),
        TraceWhole = ("trace-whole", Screen),
        Asked = ("asked", Screen, act),
        WordingSet = ("wording-set", Screen, act),
        StepsHidden = ("steps-hidden", Screen, act),
        StepsShown = ("steps-shown", Screen, act),
    }
}

impl Happens {
    /// Whether a file names a thing after it, such as `selected engine.chamber_pc`.
    pub fn has_a_thing(self) -> bool {
        matches!(self, Happens::Went | Happens::Selected | Happens::CloseUp | Happens::Asked)
    }
}

/// A fact as a file writes it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Fact {
    Holds(Holds),
    /// With its thing, if the file names one: a place, a channel, `call`, or the id of a line of the sheet.
    Happens(Happens, Option<String>),
}

impl Fact {
    /// `at-console`, `go` or `selected engine.chamber_pc`.
    pub fn read(text: &str) -> Option<Fact> {
        if let Some(holds) = Holds::from_id(text) {
            return Some(Fact::Holds(holds));
        }
        let (id, thing) = match text.split_once(' ') {
            Some((id, thing)) => (id, Some(thing)),
            None => (text, None),
        };
        let happens = Happens::from_id(id).filter(|happens| happens.has_a_thing() == thing.is_some_and(|thing| !thing.is_empty()))?;
        Some(Fact::Happens(happens, thing.map(String::from)))
    }
}

/// One entry of a `when`: a fact, or that it isn't so.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Says {
    pub not: bool,
    pub fact: Fact,
}

impl Says {
    pub fn read(text: &str) -> Option<Says> {
        let (not, rest) = match text.strip_prefix("not ") {
            Some(rest) => (true, rest),
            None => (false, text),
        };
        Some(Says { not, fact: Fact::read(rest)? })
    }

    /// Whether all of these are so, when exactly these facts hold.
    pub fn all_hold(all: &[Says], holding: &[Holds]) -> bool {
        let is_so = |says: &Says| matches!(says.fact, Fact::Holds(fact) if holding.contains(&fact)) != says.not;
        all.iter().all(is_so)
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec::Vec;

    use super::*;

    #[test]
    fn reads_facts_as_the_files_write_them() {
        assert_eq!(Fact::read("at-console"), Some(Fact::Holds(Holds::AtConsole)));
        assert_eq!(Fact::read("go"), Some(Fact::Happens(Happens::Go, None)));
        assert_eq!(Fact::read("selected call"), Some(Fact::Happens(Happens::Selected, Some("call".into()))));
        for wrong in ["selected", "selected ", "go now", "at-home", "", "not go"] {
            assert_eq!(Fact::read(wrong), None, "{wrong}");
        }
        assert_eq!(Says::read("not loss-waits"), Some(Says { not: true, fact: Fact::Holds(Holds::LossWaits) }));
    }

    #[test]
    fn a_row_is_open_while_all_of_it_is_so() {
        let row = ["at-console", "not guard-up"].map(|text| Says::read(text).expect("it is on the list"));
        assert!(Says::all_hold(&row, &[Holds::AtConsole]));
        assert!(!Says::all_hold(&row, &[Holds::AtConsole, Holds::GuardUp]));
        assert!(!Says::all_hold(&row, &[]));
        assert!(Says::all_hold(&[], &[]));
    }

    #[test]
    fn no_id_is_there_twice() {
        let mut all: Vec<&str> = Holds::ALL.iter().map(|fact| fact.id()).chain(Happens::ALL.iter().map(|fact| fact.id())).collect();
        let count = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), count);
    }
}
