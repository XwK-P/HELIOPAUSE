//! Channels by their address, and the command that a Console's switch sends.

use alloc::sync::Arc;
use core::fmt;

/// The address of a channel: one measured or commandable quantity of a vehicle or Site, such as `engine[3].chamber_pc`.
/// Consoles, Procedures and commands name it the same way (docs/tech/05, section 6). A copy costs nothing.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ChannelId(Arc<str>);

impl ChannelId {
    pub fn new(address: &str) -> ChannelId {
        ChannelId(address.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ChannelId {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Orders a two-way channel to a position. A Console sends it when a switch is thrown.
///
/// It is not one of [`Command`](crate::Command)'s yet, because the simulation has no two-way channels to carry it out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Throw {
    pub channel: ChannelId,
    pub to: bool,
}
