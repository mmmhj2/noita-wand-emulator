//! Definition for damages of a projectile

use std::collections::HashMap;

use crate::solver::projectile_definition::{ExplosionConfig};


/// Damage types dealt by a projectile.
/// 
/// Defined by `ConfigDamagesByType` in `ProjectileComponent`
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DamageTypes {
    Melee,
    /// Note that projectile damage and Projectile-typed damage are different.
    /// For example, Holy Lance (`lance_holy.xml`) projectiles have only Holy-
    /// typed damages.
    /// 
    /// Projectiles that have Projectile-typed damages have two paths:
    ///  - Set the `damage` field directly in the `ProjectileComponent`, which
    ///    assumes a Projectile-typed damage;
    ///  - Set the `projectile` field via `ConfigDamagesByType`. (I cannot find
    ///    any instances that use this path.)
    /// 
    /// These two paths can coexist for projectiles that both have Projectile-
    /// typed damage and other typed damages such as Firebolt (`grenade.xml`).
    /// 
    /// For projectiles like Holy Lance, `damage` field is typically set to 0,
    /// and `projectile` field is undefined.
    /// 
    /// It is unclear what happens if `ConfigDamagesByType/@projectile`
    /// overwrites `ProjectileComponent/@damage`. We should panic in such cases.
    Projectile,
    Explosion,
    Electricity,
    Fire,
    Drill,
    Slice,
    Ice,
    Healing,
    PhysicsHit,
    Radioactive,
    Poison,
    Overeating,
    Curse,
    Holy
}

impl TryFrom<&str> for DamageTypes {
    type Error = anyhow::Error;

    fn try_from(v: &str) -> Result<Self, Self::Error> {
        // TODO: Seems to be O(nk). Optimize this if possible.
        match v {
            "melee"         => Ok(Self::Melee),
            "projectile"    => Ok(Self::Projectile),
            "explosion"     => Ok(Self::Explosion),
            "electricity"   => Ok(Self::Electricity),
            "fire"          => Ok(Self::Fire),
            "drill"         => Ok(Self::Drill),
            "slice"         => Ok(Self::Slice),
            "ice"           => Ok(Self::Ice),
            "healing"       => Ok(Self::Healing),
            "physics_hit"   => Ok(Self::PhysicsHit),
            "radioactive"   => Ok(Self::Radioactive),
            "poison"        => Ok(Self::Poison),
            "overeating"    => Ok(Self::Overeating),
            "curse"         => Ok(Self::Curse),
            "holy"          => Ok(Self::Holy),
            _ => Err(anyhow::anyhow!("unrecognised damage type {}", v))
        }
    }
}

pub type DamageByTypes = HashMap<DamageTypes, f64>;

pub trait HasDamageByTypes {
    fn get_damage(&self, dtype: DamageTypes) -> f64;
    fn set_damage(&mut self, dtype: DamageTypes, value: f64);

    fn add_damage(&mut self, dtype: DamageTypes, delta: f64) {
        let d = self.get_damage(dtype);
        self.set_damage(dtype, d + delta);
    }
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
