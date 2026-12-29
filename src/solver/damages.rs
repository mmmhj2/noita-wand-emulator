//! Definition for damages of a projectile

use std::collections::HashMap;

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

/// Configuration for Critical Damage.
/// 
/// Critical damage applies to all types of damage of a projectile.
/// 
/// See https://noita.wiki.gg/wiki/Documentation:_ConfigDamageCritical,
/// https://noita.wiki.gg/wiki/Critical_hit
#[derive(Debug, Clone)]
pub struct CriticalDamage {
    pub chance: i32,
    /// Based on my research this multiplier is never set, and is always
    /// defaulted to 0.0. The critical multiplier is determined by
    /// [`Self::chance`] instead.
    pub multiplier: f64
}

/// Configuration for Explosion Damage.
/// 
/// Some projectiles such as bombs can explode and deal explosion damage.
/// 
/// It is unknown how a projectile's critical modifier affects its explosion
/// effects. From my observation in the game, it seems that critical of a
/// projectile does not change the damage of its explosion.
/// 
/// See https://noita.wiki.gg/wiki/Documentation:_ConfigExplosion
#[derive(Debug, Clone)]
pub struct ExplosionDamage {
    /// Explosion damage is typed as [`DamageTypes::Explosion`]
    pub damage: f64,
    pub radius: f64,
    /// I cannot find any instance of `ConfigExplosion` that includes
    /// `ConfigDamageCritical`. Maybe it is not necessary.
    pub critical: Option<CriticalDamage>
}

impl Default for ExplosionDamage {
    fn default() -> Self {
        Self {
            damage: 5.0,
            radius: 20.0,
            critical: None
        }
    }
}

/// Configuration for projectiles with velocity dependent damage.
/// 
/// See https://noita.wiki.gg/wiki/Spells_With_Damage_Scaled_By_Speed
#[derive(Debug, Clone)]
pub struct VelocityDependentDamage {
    pub initial_speed_min: f64,
    pub initial_speed_max: f64,
    
    pub die_on_low_velocity: bool,
    /// While this field is technically optional, all projectiles that
    /// has VDD should have this field defined.
    pub die_on_low_velocity_limit: f64,
    /// Minimal initial speed used for damage calculation, for maximal damage.
    /// 
    /// Defaults to 0.0, meaning no minimal speed.
    pub damage_scale_max_speed: f64,
}

impl Default for VelocityDependentDamage {
    fn default() -> Self {
        Self {
            initial_speed_min: 60.0,
            initial_speed_max: 60.0,
            die_on_low_velocity: false,
            die_on_low_velocity_limit: 50.0,
            damage_scale_max_speed: 0.0
        }
    }
}

/// Configuration for base damage of a projectile, as defined in the XML file.
/// 
/// See https://noita.wiki.gg/wiki/Documentation:_ProjectileComponent
#[derive(Debug, Clone)]
pub struct BaseDamage {
    pub damage_by_types: HashMap<DamageTypes, f64>,
    pub explosion: Option<ExplosionDamage>,
    /// I cannot find any instance of `ProjectileComponent` that includes
    /// `ConfigDamageCritical`. Maybe it is only used for runtime computation.
    pub critical: Option<CriticalDamage>,
    pub velocity: Option<VelocityDependentDamage>
}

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
