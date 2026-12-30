//! Definition for damages of a projectile

use std::collections::HashMap;

/// Damage types dealt by a projectile.
/// 
/// Defined by `ConfigDamagesByType` in `ProjectileComponent`
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DamageTypes {
    Melee,
    /// Projectile-typed damage.
    /// 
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
    /// Explosion-typed damage.
    /// 
    /// Similar to Projectile-typed damage, Explosion-typed damage is also
    /// a very special case. Projectile with Explosion-typed damage can be set
    /// by:
    ///  - `explosion` field via `ConfigDamageByType`, which indicates an
    ///    Explosion-typed damage on impact and not an actual explosion;
    ///  - `damage` field via `ConfigExplosion`, which indicates an actual
    ///    explosion.
    /// 
    /// Note that by my experiment the explosion created by the second path can
    /// still be affected by critical damage modifiers.
    /// 
    /// As of now, I cannot find any instances that uses `explosion` field.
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

impl DamageTypes {
    pub const COUNT: usize = Self::ALL.len();

    pub const ALL: [Self; 15] = [
        Self::Melee,
        Self::Projectile,
        Self::Explosion,
        Self::Electricity,
        Self::Fire,
        Self::Drill,
        Self::Slice,
        Self::Ice,
        Self::Healing,
        Self::PhysicsHit,
        Self::Radioactive,
        Self::Poison,
        Self::Overeating,
        Self::Curse,
        Self::Holy,
    ];

    pub fn iter() -> impl Iterator<Item = DamageTypes> {
        Self::ALL.into_iter()
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Melee => "melee",
            Self::Projectile => "projectile",
            Self::Explosion => "explosion",
            Self::Electricity => "electricity",
            Self::Fire => "fire",
            Self::Drill => "drill",
            Self::Slice => "slice",
            Self::Ice => "ice",
            Self::Healing => "healing",
            Self::PhysicsHit => "physics_hit",
            Self::Radioactive => "radioactive",
            Self::Poison => "poison",
            Self::Overeating => "overeating",
            Self::Curse => "curse",
            Self::Holy => "holy",
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Self::Melee => 0,
            Self::Projectile => 1,
            Self::Explosion => 2,
            Self::Electricity => 3,
            Self::Fire => 4,
            Self::Drill => 5,
            Self::Slice => 6,
            Self::Ice => 7,
            Self::Healing => 8,
            Self::PhysicsHit => 9,
            Self::Radioactive => 10,
            Self::Poison => 11,
            Self::Overeating => 12,
            Self::Curse => 13,
            Self::Holy => 14,
        }
    }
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
