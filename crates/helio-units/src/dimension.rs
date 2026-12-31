//! What kind of quantity a number is.

/// Powers of the meter, the kilogram, the second, the ampere, the kelvin, the mole and the radian.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Dimension(pub [i8; 7]);

macro_rules! dimensions {
    ($($name:ident = ($id:literal, [$($power:literal),*]),)*) => {
        impl Dimension {
            $(pub const $name: Dimension = Dimension([$($power),*]);)*

            /// Those that have a name in a Procedure, such as `speed` on a `given` line.
            pub const NAMED: &[(&str, Dimension)] = &[$(($id, Dimension::$name),)*];
        }
    };
}

dimensions! {
    NUMBER = ("number", [0, 0, 0, 0, 0, 0, 0]),
    LENGTH = ("length", [1, 0, 0, 0, 0, 0, 0]),
    AREA = ("area", [2, 0, 0, 0, 0, 0, 0]),
    VOLUME = ("volume", [3, 0, 0, 0, 0, 0, 0]),
    MASS = ("mass", [0, 1, 0, 0, 0, 0, 0]),
    TIME = ("time", [0, 0, 1, 0, 0, 0, 0]),
    CURRENT = ("current", [0, 0, 0, 1, 0, 0, 0]),
    TEMPERATURE = ("temperature", [0, 0, 0, 0, 1, 0, 0]),
    AMOUNT = ("amount", [0, 0, 0, 0, 0, 1, 0]),
    ANGLE = ("angle", [0, 0, 0, 0, 0, 0, 1]),
    SPEED = ("speed", [1, 0, -1, 0, 0, 0, 0]),
    ACCELERATION = ("acceleration", [1, 0, -2, 0, 0, 0, 0]),
    TURN = ("turn", [0, 0, -1, 0, 0, 0, 1]),
    FREQUENCY = ("frequency", [0, 0, -1, 0, 0, 0, 0]),
    FLOW = ("flow", [0, 1, -1, 0, 0, 0, 0]),
    DENSITY = ("density", [-3, 1, 0, 0, 0, 0, 0]),
    FORCE = ("force", [1, 1, -2, 0, 0, 0, 0]),
    PRESSURE = ("pressure", [-1, 1, -2, 0, 0, 0, 0]),
    ENERGY = ("energy", [2, 1, -2, 0, 0, 0, 0]),
    POWER = ("power", [2, 1, -3, 0, 0, 0, 0]),
    VOLTAGE = ("voltage", [2, 1, -3, -1, 0, 0, 0]),
    // Absorbed, in grays or sieverts.
    DOSE = ("dose", [2, 0, -2, 0, 0, 0, 0]),
    FIELD = ("field", [0, 1, -2, -1, 0, 0, 0]),
}

impl Dimension {
    /// Of a product.
    pub fn times(self, other: Dimension) -> Dimension {
        self.joined(other, 1)
    }

    /// Of a quotient.
    pub fn over(self, other: Dimension) -> Dimension {
        self.joined(other, -1)
    }

    pub fn id(self) -> Option<&'static str> {
        Dimension::NAMED.iter().find(|(_, dimension)| *dimension == self).map(|(id, _)| *id)
    }

    fn joined(self, other: Dimension, sign: i8) -> Dimension {
        let mut powers = self.0;
        powers.iter_mut().zip(other.0).for_each(|(power, more)| *power = power.saturating_add(more.saturating_mul(sign)));
        Dimension(powers)
    }
}
