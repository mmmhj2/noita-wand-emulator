//! Defintions for projectiles in XML files.

use std::collections::HashMap;

use crate::solver::damages::{DamageTypes, HasDamageByTypes};

/// Projectile types
/// 
/// See https://noita.wiki.gg/wiki/Modding:_Enums#PROJECTILE_TYPE
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProjectileType {
    Projectile,
    Lightning,
    Verlet,
    MaterialParticle
}

impl TryFrom<&str> for ProjectileType {
    type Error = anyhow::Error;

    fn try_from(v: &str) -> Result<Self, Self::Error> {
        match v {
            "PROJECTILE" => Ok(Self::Projectile),
            "LIGHTNING" => Ok(Self::Lightning),
            "VERLET" => Ok(Self::Verlet),
            "MATERIAL_PARTICLE" => Ok(Self::MaterialParticle),
            _ => Err(anyhow::anyhow!("unrecognised projectile type {}", v))
        }
    }
}

/// Configuration for projectiles with velocity dependent damage.
/// 
/// See https://noita.wiki.gg/wiki/Documentation:_VelocityComponent
#[derive(Debug, Clone)]
pub struct VelocityComponent {
    pub gravity_x: f64,
    pub gravity_y: f64,
    pub friction: f64,
    /// Seems to be unnecessary...
    pub mass: f64,
}

impl Default for VelocityComponent {
    fn default() -> Self {
        Self {
            gravity_x: 0.0,
            gravity_y: 400.0,
            friction: 0.55,
            mass: 0.05
        }
    }
}

/// Configuration for projectiles with velocity dependent damage.
/// 
/// See https://noita.wiki.gg/wiki/Spells_With_Damage_Scaled_By_Speed
#[derive(Debug, Clone)]
pub struct VelocityDependentDamageConfig {
    /// Comes from VelocityComponent
    pub velocity: VelocityComponent,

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
            velocity: Default::default(),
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
    pub projectile_type: ProjectileType,
    pub damage_by_types: HashMap<DamageTypes, f64>,
    pub explosion: Option<ExplosionConfig>,
    pub velocity: Option<VelocityDependentDamageConfig>
}

impl HasDamageByTypes for ProjectileComponentDefinition {
    fn get_damage(&self, dtype: DamageTypes) -> f64 {
        if matches!(dtype, DamageTypes::Explosion) {
            self.explosion
                .as_ref()
                .map(|e| e.damage)
                .unwrap_or(0.0)
        } else {
            self.damage_by_types.get(&dtype).cloned().unwrap_or(0.0)
        }
    }

    /// This should not be called for `ProjectileComponentDefinition`
    fn set_damage(&mut self, _dtype: DamageTypes, _value: f64) {
        panic!();
    }
}
