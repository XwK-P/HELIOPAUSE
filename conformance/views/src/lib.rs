//! Pictures of the game without a graphics card, the same on every computer, and how far two of them are apart
//! (docs/tech/07, section 5).
//!
//! Mesa's software driver draws them. Three things keep its pictures the same on processors of every maker and age:
//! the driver is told to use old instructions only (`pinned`), it never encodes a picture for the screen, because it
//! guesses at that with an instruction that each maker built differently (`studio`), and the simulation does its own
//! mathematics.

pub mod firing;
pub mod flip;
pub mod list;
pub mod picture;
pub mod pinned;
pub mod studio;
