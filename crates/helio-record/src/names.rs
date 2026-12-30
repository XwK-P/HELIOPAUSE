//! The list of names, which turns each into a number (docs/design/record/03-the-log.md, section 3.2). So an event can still name the
//! step of a Procedure that has long been rewritten.

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use helio_math::digest::Digest;
use helio_math::state::Hashed;

/// The number of a name in its campaign, 24 bits of it. **It never leaves the campaign:** recordings, reports and whatever a script
/// reads carry the name.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NameId(pub u32);

/// What a name is the name of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum NameKind {
    /// A part or a subsystem, by its family file.
    #[default]
    Part = 1,
    Channel = 2,
    /// A line of a Procedure. Line 0 is the Commit that starts the count.
    Line = 3,
    Step = 4,
    Gate = 5,
    /// A value of a plan or a design, such as `duration`.
    Value = 6,
    /// One of several, such as a metal.
    Choice = 7,
    /// The state of a switch.
    State = 8,
    Job = 9,
    Action = 10,
    Phase = 11,
    Phenomenon = 12,
    /// Of an illness or an injury.
    Cause = 13,
    /// Where a hand was, or where a report arrived.
    Console = 14,
    Site = 15,
}

helio_math::state! {
    #[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Name {
        saved pub kind: NameKind,
        /// Such as `base.static-fire`.
        saved pub id: String,
        /// Of a Procedure, and otherwise 0.
        saved pub version: u32,
        /// Of a line, a step or a gate, and otherwise 0.
        saved pub line: u32,
    }
}

impl Name {
    pub fn new(kind: NameKind, id: &str) -> Name {
        Name { kind, id: id.into(), version: 0, line: 0 }
    }
}

helio_math::state! {
    /// Every name that an event of this campaign has used. One that is in it is never changed or removed.
    #[derive(Clone, Debug, Default, PartialEq)]
    pub struct Names {
        saved names: Vec<Name>,
        cache numbers: BTreeMap<Name, NameId>,
    }
}

impl Names {
    /// The number of a name, which gets one if it has none.
    pub fn number(&mut self, name: Name) -> NameId {
        if let Some(known) = self.numbers.get(&name) {
            return *known;
        }
        let number = NameId(self.names.len() as u32);
        self.names.push(name.clone());
        self.numbers.insert(name, number);
        number
    }

    pub fn find(&self, name: &Name) -> Option<NameId> {
        self.numbers.get(name).copied()
    }

    pub fn name(&self, number: NameId) -> Option<&Name> {
        self.names.get(number.0 as usize)
    }

    /// All of them, in the order of their numbers.
    pub fn all(&self) -> &[Name] {
        &self.names
    }
}

impl FromIterator<Name> for Names {
    fn from_iter<T: IntoIterator<Item = Name>>(names: T) -> Names {
        let mut list = Names::default();
        for name in names {
            list.number(name);
        }
        list
    }
}

helio_math::state! {
    /// The part of an object, or one of its sensors.
    #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
    pub struct Component {
        saved pub name: NameId,
        /// Which one of several, from 1 on. 0 where there is only one.
        saved pub which: u8,
    }
}

impl Hashed for NameId {
    fn walk(&self, d: &mut Digest) {
        d.word(u64::from(self.0));
    }
}

impl Hashed for NameKind {
    fn walk(&self, d: &mut Digest) {
        d.word(*self as u64);
    }
}
