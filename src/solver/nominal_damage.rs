use std::path::PathBuf;

use crate::{
    solver::{
        damages::{DamageByTypes, DamageTypes, HasDamageByTypes},
        environ::Solver,
        projectile_definition::{ExplosionConfig, ProjectileType},
    },
    utils::table::shot_state,
};

/// Nominal damage of a projectile without critical.
///
/// Calculated by applying the shot state modifiers onto the projectile.
///
/// **Note:** Some projectile modifiers such as Blood to Power mutate the shot
/// state in such way that it depends on the state of the ECS. For such
/// modifiers to work, you needs to set up the ECS emulation correctly.
#[derive(Debug, Clone)]
pub struct NominalDamage {
    pub damage_by_types: DamageByTypes,
    pub explosion: Option<ExplosionConfig>,
}

impl HasDamageByTypes for NominalDamage {
    fn get_damage(&self, dtype: DamageTypes) -> f64 {
        // Explosion type damages are handled by `ExplosionConfig`
        if matches!(dtype, DamageTypes::Explosion) {
            self.explosion.as_ref().map(|e| e.damage).unwrap_or(0.0)
        } else {
            self.damage_by_types.get(&dtype).cloned().unwrap_or(0.0)
        }
    }

    fn set_damage(&mut self, dtype: DamageTypes, value: f64) {
        assert_ne!(
            dtype,
            DamageTypes::Explosion,
            "set Self::explosion for explosion damage"
        );
        self.damage_by_types.insert(dtype, value);
    }
}

impl NominalDamage {
    /// Solve the nominal damage of a given projectile.
    ///
    /// The call tree and projectile node can differ from the one used for
    /// setting up the environment. This makes it possible to experiment with
    /// wands impossible in the game.
    pub fn solve(solver: &Solver, projectile_name: &str) -> Self {
        let shot_state = solver.get_shot_state();
        if shot_state.damage_null_all > 0.0 {
            log::warn!(
                "This projectile has possible null damage. \
            Currently nominal damage solver will always return 0 in this case."
            );
            return NominalDamage {
                damage_by_types: DamageByTypes::new(),
                explosion: None,
            };
        }

        let projectile_lib = solver.get_projectile_lib();
        let projectile_file = PathBuf::from(projectile_name);

        log::info!(
            "Using projectile file: {}",
            projectile_file.to_string_lossy()
        );
        let projectile_config = projectile_lib
            .query(&projectile_file)
            .expect("projectile file should present");

        if matches!(
            projectile_config.projectile_type,
            ProjectileType::MaterialParticle
        ) {
            log::info!(
                "Projectile {} has `MATERIAL_PARTICLE` type and does no damage.",
                projectile_name
            );
            return NominalDamage {
                damage_by_types: DamageByTypes::new(),
                explosion: None,
            };
        }

        let mut nominal_damage = NominalDamage {
            damage_by_types: projectile_config.damage_by_types.clone(),
            explosion: projectile_config.explosion.clone(),
        };

        Self::add_damage(
            &mut nominal_damage,
            DamageTypes::Melee,
            shot_state.damage_melee_add,
        );
        Self::add_damage(
            &mut nominal_damage,
            DamageTypes::Projectile,
            shot_state.damage_projectile_add,
        );
        Self::add_damage(
            &mut nominal_damage,
            DamageTypes::Electricity,
            shot_state.damage_electricity_add,
        );
        Self::add_damage(
            &mut nominal_damage,
            DamageTypes::Fire,
            shot_state.damage_fire_add,
        );
        Self::add_damage(
            &mut nominal_damage,
            DamageTypes::Ice,
            shot_state.damage_ice_add,
        );
        Self::add_damage(
            &mut nominal_damage,
            DamageTypes::Slice,
            shot_state.damage_slice_add,
        );
        Self::add_damage(
            &mut nominal_damage,
            DamageTypes::Healing,
            shot_state.damage_healing_add,
        );
        Self::add_damage(
            &mut nominal_damage,
            DamageTypes::Curse,
            shot_state.damage_curse_add,
        );
        Self::add_damage(
            &mut nominal_damage,
            DamageTypes::Drill,
            shot_state.damage_drill_add,
        );

        for dtype in DamageTypes::iter() {
            if dtype == DamageTypes::Explosion { continue; }
            
            let dmg = nominal_damage.get_damage(dtype);
            if dmg < 0.0 {
                log::info!(
                    "Clamped negative damage {dmg} (type {}) to 0.0 for projectile {}.",
                    dtype.name(),
                    projectile_name
                );
                nominal_damage.set_damage(dtype, 0.0);
            }
        }

        // I'm not exactly sure how explosive damage is handled...
        if shot_state.damage_explosion_add.abs() != 0.0 || shot_state.explosion_radius.abs() != 0.0
        {
            let mut cfg = nominal_damage.explosion.unwrap_or_default();
            cfg.damage += shot_state.damage_explosion_add;

            // Negative explosion radius modifiers cannot reduce base explosion radius...
            // see https://noita.wiki.gg/wiki/Concentrated_Explosion
            cfg.radius += shot_state.explosion_radius.max(0.0);

            // ... However, explosion can be removed by some modifiers.
            nominal_damage.explosion = if cfg.damage > 0.0 { Some(cfg) } else { None }
        }

        nominal_damage
    }
}
