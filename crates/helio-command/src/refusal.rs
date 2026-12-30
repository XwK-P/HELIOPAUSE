//! Why a well-formed command had no effect. The words are text of the packs, by the id.

macro_rules! refusals {
    ($($(#[$about:meta])* $name:ident = $id:literal,)*) => {
        /// Why a well-formed command had no effect when its time came. An interface shows the same reason before the act, beside the
        /// control that can't act.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub enum Refusal {
            $($(#[$about])* $name,)*
        }

        impl Refusal {
            pub const ALL: &[Refusal] = &[$(Refusal::$name,)*];

            /// The key of its sentence is this with `refused.` before it.
            pub fn id(self) -> &'static str {
                match self { $(Refusal::$name => $id,)* }
            }
        }
    };
}

refusals! {
    /// What it names is gone, or never was there.
    NoSuchThing = "no-such-thing",
    OutOfRange = "out-of-range",
    // Of the Commit that starts a count (docs/design/procedures/03, section 3.2), in the order in which they are asked.
    TestUnderWay = "test-under-way",
    ResultNotKept = "result-not-kept",
    /// The text has no gate, and the inspection of the last firing is still to come.
    InspectionToCome = "inspection-to-come",
    PartWithoutUnit = "part-without-unit",
    BlockGrounded = "block-grounded",
    PersonStopped = "person-stopped",
    PersonOnFlight = "person-on-flight",
    PersonHurt = "person-hurt",
    PersonInTraining = "person-in-training",
    PersonNotQualified = "person-not-qualified",
    PersonUntrained = "person-untrained",
    // The article doesn't go on this stand (docs/design/articles/05, section 5.1).
    WrongPropellant = "wrong-propellant",
    DoesNotFit = "does-not-fit",
    TooStrong = "too-strong",
    TextHasError = "text-has-error",
    /// The prediction that the command names isn't there yet.
    BandsOpen = "bands-open",
    // Of a control (docs/design/procedures/04, section 4.2).
    StandLocked = "stand-locked",
    CrewAtWork = "crew-at-work",
    BeforeTheGo = "before-the-go",
    BeingStopped = "being-stopped",
    NoGoForThisTest = "no-go-for-this-test",
    /// The ending has set this control.
    EndingHasIt = "ending-has-it",
    NoPower = "no-power",
    /// There is no run that could be stopped.
    NoRun = "no-run",
    // Of a gate.
    GateNotOpen = "gate-not-open",
    /// The go was given for a gate that had every limit held, and one doesn't hold any more.
    LimitPassedSince = "limit-passed-since",
    // Of a unit and a design.
    DoesNotClose = "does-not-close",
    /// A count waits for this unit.
    UnitInUse = "unit-in-use",
    UnitLost = "unit-lost",
    // Of a result.
    TestNotOver = "test-not-over",
    AlreadyKept = "already-kept",
}
