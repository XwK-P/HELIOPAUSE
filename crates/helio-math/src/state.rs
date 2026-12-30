//! How the campaign's state is declared (docs/tech/04, section 3).
//!
//! `state!` makes a struct whose every field says how it is kept. A field without such a word doesn't compile, so
//! whoever adds one has to choose. A wrong word does compile. So a test has to change each field that the future depends
//! on and see that the hash changes.
//!
//! | Word | Saved | Hashed | For |
//! |---|---|---|---|
//! | `saved` | yes | yes | What the future depends on |
//! | `label` | yes | no | Names and notes that only people read |
//! | `cache` | no | no | What can be worked out again. Emptying it changes no result |
//!
//! ```
//! helio_math::state! {
//!     /// A tank.
//!     #[derive(Clone)]
//!     pub struct Tank {
//!         label pub name: String,
//!         saved pub mass: f64,
//!     }
//! }
//! ```
//!
//! ```compile_fail
//! helio_math::state! {
//!     pub struct Tank {
//!         pub mass: f64,
//!     }
//! }
//! ```

extern crate alloc;

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::sync::Arc;
use alloc::vec::Vec;

use crate::DVec3;
use crate::digest::Digest;

/// Something whose fingerprint can be taken: every number in it, bit for bit, in a fixed order.
pub trait Hashed {
    fn walk(&self, d: &mut Digest);

    /// The fingerprint of this alone.
    fn digest(&self) -> u64 {
        let mut d = Digest::default();
        self.walk(&mut d);
        d.finish()
    }
}

/// See the head of this file.
#[macro_export]
macro_rules! state {
    ($(#[$about:meta])* $public:vis struct $name:ident { $($(#[$note:meta])* $kept:ident $vis:vis $field:ident: $type:ty),* $(,)? }) => {
        $(#[$about])*
        $public struct $name {
            $($(#[$note])* $vis $field: $type,)*
        }

        impl $crate::state::Hashed for $name {
            fn walk(&self, d: &mut $crate::digest::Digest) {
                $($crate::state!(@$kept self.$field, stringify!($field), d);)*
            }
        }
    };
    (@saved $value:expr, $name:expr, $d:expr) => {
        $d.text($name);
        $crate::state::Hashed::walk(&$value, $d);
    };
    (@label $value:expr, $name:expr, $d:expr) => {};
    (@cache $value:expr, $name:expr, $d:expr) => {};
}

macro_rules! as_word {
    ($($type:ty),*) => {
        $(impl Hashed for $type {
            fn walk(&self, d: &mut Digest) {
                d.word(*self as u64);
            }
        })*
    };
}
as_word!(bool, u8, u16, u32, u64, i64);

impl Hashed for f64 {
    fn walk(&self, d: &mut Digest) {
        d.number(*self);
    }
}

impl Hashed for DVec3 {
    fn walk(&self, d: &mut Digest) {
        d.numbers(&self.to_array());
    }
}

impl Hashed for String {
    fn walk(&self, d: &mut Digest) {
        d.text(self);
    }
}

/// Whether something is shared makes no difference.
impl<T: Hashed> Hashed for Arc<T> {
    fn walk(&self, d: &mut Digest) {
        T::walk(self, d);
    }
}

impl<T: Hashed> Hashed for Option<T> {
    fn walk(&self, d: &mut Digest) {
        d.word(u64::from(self.is_some()));
        if let Some(value) = self {
            value.walk(d);
        }
    }
}

impl<T: Hashed> Hashed for Vec<T> {
    fn walk(&self, d: &mut Digest) {
        d.word(self.len() as u64);
        for value in self {
            value.walk(d);
        }
    }
}

impl<T: Hashed, const N: usize> Hashed for [T; N] {
    fn walk(&self, d: &mut Digest) {
        for value in self {
            value.walk(d);
        }
    }
}

impl<A: Hashed, B: Hashed> Hashed for (A, B) {
    fn walk(&self, d: &mut Digest) {
        self.0.walk(d);
        self.1.walk(d);
    }
}

impl<A: Hashed, B: Hashed, C: Hashed> Hashed for (A, B, C) {
    fn walk(&self, d: &mut Digest) {
        self.0.walk(d);
        self.1.walk(d);
        self.2.walk(d);
    }
}

impl<K: Hashed, V: Hashed> Hashed for BTreeMap<K, V> {
    fn walk(&self, d: &mut Digest) {
        d.word(self.len() as u64);
        for (key, value) in self {
            key.walk(d);
            value.walk(d);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::state! {
        struct Tank {
            label name: String,
            saved mass: f64,
            saved valves: Vec<bool>,
            cache level: Option<f64>,
        }
    }

    fn tank() -> Tank {
        Tank { name: "aft".into(), mass: 12.0, valves: [true, false].into(), level: None }
    }

    #[test]
    fn sees_what_is_saved_and_nothing_else() {
        let Tank { name, level, .. } = tank();
        assert_eq!((name.as_str(), level), ("aft", None));
        let first = tank().digest();
        assert_eq!(Tank { name: "fore".into(), level: Some(1.0), ..tank() }.digest(), first);
        assert_ne!(Tank { mass: 12.0_f64.next_up(), ..tank() }.digest(), first);
        assert_ne!(Tank { valves: [true].into(), ..tank() }.digest(), first);
    }

    #[test]
    fn equal_numbers_under_other_names_differ() {
        crate::state! {
            struct Bottle {
                saved volume: f64,
                saved valves: Vec<bool>,
            }
        }
        let bottle = Bottle { volume: 12.0, valves: [true, false].into() };
        assert_ne!(bottle.digest(), tank().digest());
    }
}
