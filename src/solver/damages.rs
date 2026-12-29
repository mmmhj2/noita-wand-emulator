//! Definition for damages of a projectile

use std::collections::HashMap;

use crate::solver::projectile_definition::{DamageTypes, ExplosionDamage};

/// Nominal damage of a projectile without critical.
/// 
/// Calculated by applying the shot state modifiers onto the projectile.
/// 
/// **Note:** Some projectile modifiers such as Blood to Power mutate the shot
/// state in such way that it depends on the state of the ECS. For such
/// modifiers to work, you needs to set up the ECS emulation correctly.
#[derive(Debug, Clone)]
pub struct NominalDamage {
    pub damage_by_types: HashMap<DamageTypes, f64>,
    pub explosion: Option<ExplosionDamage>,
}

#[derive(Debug, Clone)]
pub enum ResolvedCriticalDamageEnum {
    /// Critical hit is guaranteed if its chance exceeds 100%.
    /// 
    /// This variant contains guaranteed critical damage.
    Guaranteed(HashMap<DamageTypes, f64>),
    /// Critical hit is possible if its chance is between 0% and 100%.
    /// 
    /// This variant contains critical damage and critical chance.
    /// 
    /// Vanllia Noita has a minimal critical chance of 1%.
    Possible((HashMap<DamageTypes, f64>, f64)),
}

/// Critical damage counting in the critical chance and modifier.
/// 
/// Special critical modifier such as *Critical On Bloody Enemies* are
/// calculated as follows:
///  1. Examine the `extra_entities` of the shot state to determine the
///    number of modifiers;
///  2. Check the `material_trail` prop of shot state;
///  3. Check projectiles in the same group for material projectiles;
///  4. If any of the above checks find corresponding material, +100% critical
///     chance to the projectile.
///
#[derive(Debug, Clone)]
pub struct ResolvedCriticalDamage {
    pub critical_damage: ResolvedCriticalDamageEnum,
}

/// this struct is for projectiles that has velocity dependent damages.
/// 
/// This special damage mechanism only works for Projectile damage type. For
/// certain projectiles like arrow to exploit this mechanism, additional
/// projectile damages must be added via the shot state. See
/// https://noita.wiki.gg/wiki/Spells_With_Damage_Scaled_By_Speed
/// for more details.
/// 
/// Since we don't have velocity emulation, it is simply calculated by:
///  1. Calculate the minimal and maximal initial speed by multiplying
///     `speed_min` and `speed_max` of the projectile and `speed_multiplier` of
///     the shot state.
///  2. Clamp the result by `die_on_low_velocity_limit`, and halt if maximal
///     inital speed is still smaller than the limit.
///  3. Clamp the minimal result by `damage_scale_max_speed`.
///  4. Determine the maximal possible speed (terminal velocity) of the
///     projectile.
///  5. Calculate the multiplier with minimal initial speed and terminal
///     velocity.
/// 
/// It could be significantly larger than the actual in-game damage.
#[derive(Debug, Clone)]
pub struct MaximalSpeedDamage {
    pub projectile: f64
}
