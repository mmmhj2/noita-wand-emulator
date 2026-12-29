//! Defintions for projectiles in XML files.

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


/// Configuration for projectiles with velocity dependent damage.
/// 
/// See https://noita.wiki.gg/wiki/Spells_With_Damage_Scaled_By_Speed
#[derive(Debug, Clone)]
pub struct VelocityDependentDamageConfig {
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

impl Default for VelocityDependentDamageConfig {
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

/// Configuration for Explosion Damage.
/// 
/// Some projectiles such as bombs can explode and deal explosion damage.
/// 
/// It is unknown how a projectile's critical modifier affects its explosion
/// effects. From my observation in the game, it seems that critical of a
/// projectile does not change the damage of its explosion.
/// 
/// *Note:* `ConfigDamageCritical` config is ignored.
/// 
/// See https://noita.wiki.gg/wiki/Documentation:_ConfigExplosion
#[derive(Debug, Clone)]
pub struct ExplosionConfig {
    /// Explosion damage is typed as [`DamageTypes::Explosion`]
    pub damage: f64,
    pub radius: f64
}

impl Default for ExplosionConfig {
    fn default() -> Self {
        Self {
            damage: 5.0,
            radius: 20.0
        }
    }
}

/// Definition of a projectile that are needed, as defined in the XML file.
/// 
/// *Note:* `ConfigDamageCritical` config is ignored. No projectiles as of now
/// uses it.
/// 
/// See https://noita.wiki.gg/wiki/Documentation:_ProjectileComponent
#[derive(Debug, Clone)]
pub struct ProjectileComponentDefinition {
    pub damage_by_types: HashMap<DamageTypes, f64>,
    pub explosion: Option<ExplosionConfig>,
    pub velocity: Option<VelocityDependentDamageConfig>
}
