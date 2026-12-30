//! What a test found to be otherwise than a document says.

use std::fmt::Debug;

/// A list of differences. Each is printed as it is found, so that a builder sees what to mend.
#[derive(Debug, Default)]
pub struct Found {
    about: String,
    pub list: Vec<String>,
}

impl Found {
    /// `about` is what the list is of, such as "the choices of base.tank".
    pub fn about(about: &str) -> Found {
        Found { about: about.into(), list: Vec::new() }
    }

    pub fn note(&mut self, said: impl Into<String>) {
        let said = said.into();
        println!("{}: {said}", self.about);
        self.list.push(said);
    }

    /// Notes it if the two aren't the same. `of` says of what they are.
    pub fn same<T: PartialEq + Debug>(&mut self, of: &str, is: &T, should: &T) {
        if is != should {
            self.note(format!("{of} is {is:?} and should be {should:?}"));
        }
    }

    pub fn holds(&mut self, so: bool, else_said: impl FnOnce() -> String) {
        if !so {
            self.note(else_said());
        }
    }

    /// Notes each name that only one of two lists has, and each that stands in the first more than once.
    pub fn same_names(&mut self, of: &str, are: &[String], should: &[String]) {
        for name in should {
            self.holds(are.contains(name), || format!("{of}: {name} is missing"));
        }
        for (index, name) in are.iter().enumerate() {
            self.holds(should.contains(name), || format!("{of}: {name} is in no table"));
            self.holds(!are[..index].contains(name), || format!("{of}: {name} is there twice"));
        }
    }

    pub fn count(&self) -> f64 {
        self.list.len() as f64
    }
}
