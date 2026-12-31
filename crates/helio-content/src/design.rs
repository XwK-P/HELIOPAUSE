//! Drafts, blocks and vehicles (docs/tech/06, section 7.2).

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use helio_math::digest::Digest;
use helio_math::state::Hashed;
use helio_record::DefinitionHash;
use helio_shape::console::Changes;

use crate::{Content, Family, write};

/// A value as a design keeps it. Together with its family it has a unit.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Chosen {
    /// A whole number of steps, counted from zero.
    Steps(i64),
    Name(String),
}

/// A design of a part that is finished and never changes.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub family: String,
    /// Every parameter, defaults included.
    pub values: BTreeMap<String, Chosen>,
    /// How many are fitted of each measured channel that can have some.
    pub sensors: BTreeMap<String, u8>,
    /// What the vehicle gave it, in SI units.
    pub given: BTreeMap<String, f64>,
    /// Of one that comes with a pack. It doesn't count in the hash.
    pub id: Option<String>,
}

impl Block {
    /// Its text, which can be written in one way only.
    pub fn written(&self, family: &Family) -> String {
        write::block(self, family)
    }

    /// Of its family's text, its values, its sensors and what it was given.
    pub fn hash(&self, family: &Family) -> DefinitionHash {
        let mut d = Digest::default();
        family.hash.walk(&mut d);
        self.walk(&mut d);
        DefinitionHash(d.finish())
    }
}

impl Hashed for Chosen {
    fn walk(&self, d: &mut Digest) {
        match self {
            Chosen::Steps(steps) => {
                d.word(1);
                steps.walk(d);
            }
            Chosen::Name(name) => {
                d.word(2);
                name.walk(d);
            }
        }
    }
}

impl Hashed for Block {
    /// `id` is a name and counts for nothing.
    fn walk(&self, d: &mut Digest) {
        self.family.walk(d);
        self.values.walk(d);
        self.sensors.walk(d);
        self.given.walk(d);
    }
}

/// What the player is drawing. It has parts and joints as a vehicle does. A part that is alone on the Bench has the empty name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Draft {
    pub parts: Vec<(String, DraftPart)>,
    pub joints: Vec<Joint>,
    /// Of the whole, such as `wind_allowance`.
    pub values: BTreeMap<String, Chosen>,
    /// The pairs that join two parts, by the value that is solved.
    pub solve: BTreeMap<String, Solve>,
    /// How the player has arranged its Console. No hash of a block has it.
    pub console: Changes,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DraftPart {
    /// It never changes.
    Built(Block),
    Open(OpenPart),
    /// Another draft of the player's, by its number. It was a block until a rewind took that back (docs/tech/04, section 5). The part
    /// is whatever that draft is now, and the next Commit makes a block of it again.
    Draft(u32),
}

impl Draft {
    /// The same with the content of each draft that a part names, as `helio-design` wants it. Whoever holds the drafts calls this.
    /// Before one is thrown away it goes for good into the parts that name it.
    pub fn filled<'a>(&self, draft: impl Fn(u32) -> Option<&'a Draft>) -> Draft {
        let part = |held: &DraftPart| match held {
            DraftPart::Draft(number) => draft(*number).and_then(|named| named.parts.first()).map_or_else(|| held.clone(), |(_, part)| part.clone()),
            _ => held.clone(),
        };
        Draft { parts: self.parts.iter().map(|(name, held)| (name.clone(), part(held))).collect(), ..self.clone() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OpenPart {
    pub family: String,
    /// What the player has set. The others stand at their default.
    pub values: BTreeMap<String, Chosen>,
    pub sensors: BTreeMap<String, u8>,
    pub solve: BTreeMap<String, Solve>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Solve {
    /// The simulation sizes it.
    Auto,
    /// The value is found that gives this result, such as `thrust = 230 kN`.
    Holds { figure: String, value: f64 },
}

/// A draft that has settled: every value on its step.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Values {
    /// Each part as the block that it would become.
    pub parts: Vec<(String, Block)>,
    pub joints: Vec<Joint>,
    pub own: BTreeMap<String, Chosen>,
}

impl Values {
    pub fn part(&self, name: &str) -> Option<&Block> {
        self.parts.iter().find(|(part, _)| part == name).map(|(_, block)| block)
    }

    /// The text of a vehicle or of what stands on a stand, as a Commit carries it. It can be written in one way only, and each part stands
    /// in it by the hash of its block.
    pub fn written(&self, content: &Content) -> String {
        write::values(self, content)
    }

    /// Of the hashes of its blocks, its joints and its own values.
    pub fn hash(&self, content: &Content) -> DefinitionHash {
        // A part without its family has no hash, and then neither the text nor this says what it is.
        let hash = |block: &Block| content.families.get(&block.family).map(|family| block.hash(family));
        let mut parts: Vec<_> = self.parts.iter().map(|(name, block)| (name.clone(), hash(block))).collect();
        parts.sort();
        let mut joints = self.joints.clone();
        joints.sort_by(|a, b| a.from.cmp(&b.from));
        let mut d = Digest::default();
        parts.walk(&mut d);
        joints.walk(&mut d);
        self.own.walk(&mut d);
        DefinitionHash(d.finish())
    }
}

/// `oxygen.outlet`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    pub part: String,
    pub attach: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    pub from: Point,
    pub to: Point,
    /// Of a box in a room, from its lower end to the middle of the box, m.
    pub height: Option<f64>,
}

impl Hashed for Joint {
    fn walk(&self, d: &mut Digest) {
        [&self.from.part, &self.from.attach, &self.to.part, &self.to.attach].iter().for_each(|name| d.text(name));
        self.height.walk(d);
    }
}

/// An assembly that comes with a pack.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vehicle {
    pub id: String,
    /// The id of a block or of another vehicle for each.
    pub parts: Vec<(String, String)>,
    pub joints: Vec<Joint>,
    pub values: BTreeMap<String, Chosen>,
    pub console: Changes,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_that_names_a_draft_is_what_that_draft_is() {
        let open = |family: &str| DraftPart::Open(OpenPart { family: family.into(), ..OpenPart::default() });
        let alone = Draft { parts: [(String::new(), open("base.finch"))].into(), ..Draft::default() };
        let whole = Draft { parts: [("engine".into(), DraftPart::Draft(3)), ("oxygen".into(), open("base.tank"))].into(), ..Draft::default() };
        let filled = whole.filled(|number| (number == 3).then_some(&alone));
        assert_eq!(filled.parts, [("engine".into(), open("base.finch")), ("oxygen".into(), open("base.tank"))]);
        // One that is gone stays named, and `settle` refuses it.
        assert_eq!(whole.filled(|_| None), whole);
    }
}
