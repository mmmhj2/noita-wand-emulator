//! Solver for projectile damages.
//! 
//! Spells that work by spawning additional entities and running Lua scripts on
//! these entities cannot be emulated correctly. This is a known limitation
//! and sadly a proper solution other than a fully fledged world simulation is
//! unlikely to be found.

pub mod damages;
pub mod environ;
pub mod projectile_definition;
pub mod projectile_lib;

pub mod nominal_damage;
pub mod critical_damage;
pub mod velocity_dependent_damage;
