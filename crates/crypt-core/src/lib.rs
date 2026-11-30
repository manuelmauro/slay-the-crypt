//! The rules of slay-the-crypt, with no Bevy dependency
//! (pure-beat-stepped-combat-core). The design documents in `docs/` are the
//! specification; requirement ids such as `combat FR-006` are cited where
//! each rule is implemented and tested.

pub mod calibration;
pub mod card;
pub mod combat;
pub mod content;
pub mod encounter;
pub mod enemy;
pub mod groove;
pub mod guide;
pub mod inspect;
pub mod reward;
pub mod rng;
pub mod timing;

#[cfg(test)]
mod acceptance;
