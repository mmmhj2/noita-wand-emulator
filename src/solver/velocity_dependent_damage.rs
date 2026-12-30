//! Solver for velocity-dependent projectile damage.

use crate::solver::{critical_damage::CriticalDamage, damages::{DamageByTypes, DamageTypes, HasDamageByTypes}, environ::Solver};

#[derive(Debug, Clone)]
pub struct MaximalVelocityDamage {
    pub projectile_damage: f64
}

impl MaximalVelocityDamage {
    const TERMINAL_SPEED: f64 = 1000.0;
    /// Solver for velocity dependent damage.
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
    /// 
    /// This mechanism is multiplicative. Order of application does not matter.
    pub fn solve(
        solver: &Solver,
        projectile_name: &str,
        base_damage: &CriticalDamage
    ) -> Option<Self> {
        let projectile = solver
            .get_projectile(projectile_name)
            .expect("projectile not found");

        if projectile.velocity.is_none() {
            log::warn!(
                "Projectile {} does not have velocity dependent damage.",
                projectile_name
            );
            return None;
        };
        let vdd = projectile.velocity.as_ref().unwrap();

        // TODO: clean up this temp patchwork
        let base_damage = if let Some(stained) = &base_damage.damage_with_stain {
            stained.get(&DamageTypes::Projectile).cloned().unwrap_or(0.0)
        } else {
            base_damage.get_damage(DamageTypes::Projectile)
        };
        if base_damage == 0.0 {
            log::warn!("Projectile does not have any projectile-typed damage.");
            return None;
        };

        let speed_min = vdd.initial_speed_min * solver.get_shot_state().speed_multiplier;
        let speed_max = vdd.initial_speed_max * solver.get_shot_state().speed_multiplier;
        if vdd.die_on_low_velocity & (speed_max < vdd.die_on_low_velocity_limit) {
            log::warn!(
                "Initial speed for projectile is too slow. \
                Maximum initial speed is {} * {} = {} but the lower limit is {}.",
                speed_max,
                vdd.initial_speed_max,
                solver.get_shot_state().speed_multiplier,
                vdd.die_on_low_velocity_limit
            );
            return None;
        };

        let speed_min = speed_min.max(vdd.damage_scale_max_speed);
        let mult = Self::TERMINAL_SPEED / speed_min;
        Some(Self { projectile_damage: base_damage * mult })
    }
}
