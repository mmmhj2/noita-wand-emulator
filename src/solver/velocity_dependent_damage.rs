//! Solver for velocity-dependent projectile damage.

use crate::solver::{
    critical_damage::CriticalDamage, damages::{DamageTypes, HasDamageByTypes}, environ::Solver, nominal_damage::{self, NominalDamage}, projectile_definition::ProjectileComponentDefinition, velocity_dependent_damage::MaximalVelocityDamage::{Conditional, NotApplicable, Unconditional},
};

#[derive(Debug, Clone)]
pub enum MaximalVelocityDamage {
    /// The maximal damage can be reached unconditionally, so long as there
    /// is enough time for acceleration.
    Unconditional(f64),
    /// The maximal damage can only be reached conditionally.
    ///
    /// Examples include dependency on randomization of inital speed,
    /// gravitaional or air friction acceleration on the first frame.
    Conditional(f64),
    NotApplicable,
}

impl MaximalVelocityDamage {
    const TERMINAL_SPEED: f64 = 1000.0;

    pub fn velocity_contribution(&self) -> f64 {
        match self {
            Self::Unconditional(value) | Self::Conditional(value) => {
                *value
            }
            Self::NotApplicable => 0.0,
        }
    }


    /// Do one frame of speed calculation.
    ///
    /// Used to determine whether the projectile can survive the speed cut off
    /// after the first frame.
    ///
    /// Only speed magnitude is considered, and its direction is always assumed
    /// to be the same as or opposite to the gravitation, so this function
    /// always yields the maximal and minimal possible speed.
    fn step_frame(
        initial_speed_min: f64,
        initial_speed_max: f64,
        gravity_y: f64,
        friction: f64,
    ) -> (f64, f64) {
        assert!((0.0 <= initial_speed_min) & (initial_speed_min <= initial_speed_max));
        let gravity_y = gravity_y.abs() / 60.0;
        let friction = 1.0 - friction / 60.0;

        let mut v = [
            initial_speed_max + gravity_y,
            initial_speed_max - gravity_y,
            initial_speed_min + gravity_y,
            initial_speed_min - gravity_y,
        ]
        .map(|f| f.abs());
        v.sort_by(|a, b| a.partial_cmp(b).expect("NaN should not appear in speeds."));

        (v[0] * friction, v[3] * friction)
    }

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
    ///  2. Evaluate the speed interval after the first frame, effected by
    ///     gravity and air friction.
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
    fn solve(solver: &Solver, projectile: &ProjectileComponentDefinition, projectile_damage: f64) -> Self {
        if projectile.velocity.is_none() {
            log::warn!("Projectile does not have velocity dependent damage.");
            return NotApplicable;
        };
        let vdd = projectile.velocity.as_ref().unwrap();

        if projectile_damage == 0.0 {
            log::warn!("Projectile does not have any projectile-typed damage.");
            return NotApplicable;
        };
        let shot_state = solver.get_shot_state();
        let speed_min = vdd.initial_speed_min * shot_state.speed_multiplier;
        let speed_max = vdd.initial_speed_max * shot_state.speed_multiplier;
        let gravity_y = vdd.velocity.gravity_y + shot_state.gravity;
        let friction = vdd.velocity.friction;
        let (speed_min, speed_max) = Self::step_frame(speed_min, speed_max, gravity_y, friction);

        if vdd.die_on_low_velocity & (speed_max < vdd.die_on_low_velocity_limit) {
            log::warn!(
                "Initial speed for projectile is too slow. \
                Maximum initial speed is {} after one frame, \
                but the lower limit is {}.",
                speed_max,
                vdd.die_on_low_velocity_limit
            );
            return NotApplicable;
        };

        if vdd.die_on_low_velocity & (speed_min < vdd.die_on_low_velocity_limit) {
            log::info!(
                "Minimal initial speed for projectile is too slow. \
                Result can only be achieved with due randomization."
            );
            let speed_min = vdd
                .die_on_low_velocity_limit
                .max(vdd.damage_scale_max_speed);
            let mult = Self::TERMINAL_SPEED / speed_min;
            return Conditional(projectile_damage * mult);
        }

        let speed_min = speed_min.max(vdd.damage_scale_max_speed);
        let mult = Self::TERMINAL_SPEED / speed_min;
        Unconditional(projectile_damage * mult)
    }

    /// Determine the velocity depenedent damage from critical damage.
    /// 
    /// In this case the expectation of projectile damage is used.
    pub fn solve_with_critical(
        solver: &Solver,
        projectile_name: &str,
        nominal_damage: &NominalDamage,
        critical: &CriticalDamage
    ) -> Result<Self, anyhow::Error> {
        let projectile = solver
            .get_projectile(projectile_name)
            .ok_or(anyhow::anyhow!("projectile not found"))?;
        let prob = critical.critical_probability();
        let projectile_damage = critical.get_damage(DamageTypes::Projectile) * (prob) + nominal_damage.get_damage(DamageTypes::Projectile) * (1.0 - prob);
        Ok(Self::solve(solver, projectile, projectile_damage))
    }

    /// Determine the velocity depenedent damage from nominal damage.
    pub fn solve_with_normial(
        solver: &Solver,
        projectile_name: &str,
        nominal_damage: &NominalDamage,
    ) -> Result<Self, anyhow::Error> {
        let projectile = solver
            .get_projectile(projectile_name)
            .ok_or(anyhow::anyhow!("projectile not found"))?;
        let projectile_damage = nominal_damage.get_damage(DamageTypes::Projectile);
        Ok(Self::solve(solver, projectile, projectile_damage))
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn velocity_contribution_includes_conditional_maxima() {
        assert_eq!(
            MaximalVelocityDamage::Unconditional(1.5).velocity_contribution(),
            1.5
        );
        assert_eq!(
            MaximalVelocityDamage::Conditional(2.5).velocity_contribution(),
            2.5
        );
        assert_eq!(
            MaximalVelocityDamage::NotApplicable.velocity_contribution(),
            0.0
        );
    }
}
