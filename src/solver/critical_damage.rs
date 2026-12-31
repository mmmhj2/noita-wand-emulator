//! Solver for critical damage

use crate::solver::{
    damages::{DamageByTypes, DamageTypes, HasDamageByTypes},
    environ::{MaterialStainConfig, Solver},
};

#[derive(Debug, Clone)]
pub enum CriticalDamage {
    /// Critical damage is independent of the target's material stains.
    ///
    /// The first field is the critical damage, and the second is the critical
    /// chance in percent. A chance above 100% guarantees a critical hit and
    /// contributes extra multiplier to the damage.
    Independent(DamageByTypes, i64),
    /// Critical damage depends on the target's material stains.
    ///
    /// This is likely the case if the projectile group contains spells such as
    /// *Critical On Bloody Enemies*, and the configured stains match at least
    /// one such modifier. In that case a critical hit is guaranteed, and this
    /// variant presents the maximal possible critical damage under the current
    /// configuration.
    DependentMaximal(DamageByTypes),
}

impl CriticalDamage {
    pub fn critical_probability(&self) -> f64 {
        match self {
            Self::Independent(_, chance) => (*chance as f64 / 100.0).clamp(0.0, 1.0),
            Self::DependentMaximal(_) => 1.0,
        }
    }
}

#[derive(Debug, Default)]
struct SpecialCriticalModifierCount {
    pub water: usize,
    pub blood: usize,
    pub oil: usize,
    pub fire: usize,
}

impl SpecialCriticalModifierCount {
    pub fn any(&self) -> bool {
        self.water > 0 || self.blood > 0 || self.oil > 0 || self.fire > 0
    }

    pub fn matches(&self, stain: &MaterialStainConfig) -> bool {
        (self.water > 0 && stain.water)
            || (self.blood > 0 && stain.blood)
            || (self.oil > 0 && stain.oil)
            || (self.fire > 0 && stain.fire)
    }
}

impl HasDamageByTypes for CriticalDamage {
    fn get_damage(&self, dtype: super::damages::DamageTypes) -> f64 {
        let damage = match self {
            Self::Independent(damage, _) | Self::DependentMaximal(damage) => damage,
        };
        damage.get(&dtype).cloned().unwrap_or(0.0)
    }

    fn set_damage(&mut self, dtype: super::damages::DamageTypes, value: f64) {
        let damage = match self {
            Self::Independent(damage, _) | Self::DependentMaximal(damage) => damage,
        };
        damage.insert(dtype, value);
    }
}

impl CriticalDamage {
    fn count_modifiers(solver: &Solver) -> SpecialCriticalModifierCount {
        let mut count: SpecialCriticalModifierCount = Default::default();

        let extra_entities = solver.get_shot_state().extra_entities.split(',');

        for entity in extra_entities {
            if entity.ends_with("hitfx_burning_critical_hit.xml") {
                count.fire += 1;
            } else if entity.ends_with("hitfx_critical_water.xml") {
                count.water += 1;
            } else if entity.ends_with("hitfx_critical_oil.xml") {
                count.oil += 1;
            } else if entity.ends_with("hitfx_critical_blood.xml") {
                count.blood += 1;
            }
        }

        count
    }

    fn get_mult_from_chance(chance: f64) -> f64 {
        5.0 * chance.max(1.0)
    }

    /// Solve critical damage of a projectile.
    ///
    /// Explosion damages, even if exist in `ConfigExplosion`, will be folded
    /// into the unified damage field.
    ///
    /// TODO: refinement on critical modifier calc.
    /// Special critical modifier such as *Critical On Bloody Enemies* should be
    /// calculated as follows:
    ///  1. Examine the `extra_entities` of the shot state to determine the
    ///    number of modifiers;
    ///  2. Check the `material_trail` prop of shot state;
    ///  3. Check projectiles in the same group for material;
    ///  4. If any of the above checks find corresponding material, +100%
    ///     critical chance to the projectile for each matching modifier.
    pub fn solve(solver: &Solver, source: &impl HasDamageByTypes) -> Self {
        let crit_chance = (solver.get_shot_state().damage_critical_chance as f64) / 100.0;
        let crit_mult = Self::get_mult_from_chance(crit_chance);
        let chance = solver.get_shot_state().damage_critical_chance.max(1);

        let mut damage = DamageByTypes::new();
        for dtype in DamageTypes::iter() {
            damage.insert(dtype, crit_mult * source.get_damage(dtype));
        }

        let special_modifiers = Self::count_modifiers(solver);
        let stain = solver.get_material_stain_config();
        let damage_with_stain = if special_modifiers.matches(stain) {
            let crit_chance = crit_chance
                + if stain.blood {
                    1.0 * special_modifiers.blood as f64
                } else {
                    0.0
                }
                + if stain.fire {
                    1.0 * special_modifiers.fire as f64
                } else {
                    0.0
                }
                + if stain.oil {
                    1.0 * special_modifiers.oil as f64
                } else {
                    0.0
                }
                + if stain.water {
                    1.0 * special_modifiers.water as f64
                } else {
                    0.0
                };
            let crit_mult = Self::get_mult_from_chance(crit_chance);
            let mut damage = DamageByTypes::new();
            for dtype in DamageTypes::iter() {
                damage.insert(dtype, crit_mult * source.get_damage(dtype));
            }
            Some(damage)
        } else {
            None
        };

        if let Some(damage) = damage_with_stain {
            Self::DependentMaximal(damage)
        } else {
            Self::Independent(damage, chance)
        }
    }
}

#[cfg(test)]
mod test {

    use super::*;
    use crate::{
        driver::wand_generator::{WandGenerator, Spell},
        lua_vm,
        solver::{nominal_damage::NominalDamage, projectile_lib::ProjectileLibrary},
        utils::call_graph::stack_frames::ProjectileStackFrame::ProjectileSpawn,
    };
    use std::{collections::HashMap, path::PathBuf};

    const EVAL_SCRIPT: &str = r#"_start_shot(99999)
_draw_actions_for_shot(true)
"#;

    /// Evaluate the critical hit property of the first projectile
    fn eval(spells: &[&'static str]) -> CriticalDamage {
        let path: PathBuf = [r".", "resources"].iter().collect();
        let vm = lua_vm::LuaVM::try_new(&path).unwrap();

        let driver = WandGenerator::new();
        let spells: Vec<Spell> = spells
            .iter()
            .map(|name| Spell::new(std::borrow::Cow::Borrowed(name)))
            .collect();
        driver
            .with_spells(spells.into_iter())
            .build_chunk(&vm.get_vm())
            .exec()
            .unwrap();
        vm.get_vm().load(EVAL_SCRIPT).exec().unwrap();

        let tracker = vm.get_tracker();
        let projectile_lib = ProjectileLibrary::parse(&PathBuf::from("./resources/")).unwrap();
        let solver = Solver::from_call_tree(
            &projectile_lib,
            &tracker.get_projectile_stack_tracker().get_call_tree(),
            0,
        );

        if let ProjectileSpawn(projectile) = tracker
            .get_projectile_stack_tracker()
            .get_call_tree()
            .data(1)
        {
            let nominal = NominalDamage::solve(&solver, &projectile);
            CriticalDamage::solve(&solver, &nominal)
        } else {
            panic!()
        }
    }

    #[test]
    fn critical_damage() {
        // We can mock projectile call stacks directly, but it is easier to just emulate it.
        const SPELLS: [&'static str; 2] = ["CRITICAL_HIT", "SLOW_BULLET"];

        let _ = simple_logger::SimpleLogger::new()
            .with_level(log::LevelFilter::Warn)
            .init();

        let crit = eval(&SPELLS);
        assert!(matches!(crit, CriticalDamage::Independent(_, 15)));
    }

    #[test]
    fn special_critical_damage_no_stain() {
        const SPELLS: [&'static str; 5] = [
            "HITFX_BURNING_CRITICAL_HIT",
            "HITFX_CRITICAL_WATER",
            "HITFX_CRITICAL_OIL",
            "HITFX_CRITICAL_BLOOD",
            "SLOW_BULLET",
        ];

        let _ = simple_logger::SimpleLogger::new()
            .with_level(log::LevelFilter::Warn)
            .init();

        let crit = eval(&SPELLS);
        assert!(matches!(crit, CriticalDamage::Independent(_, 1)));
    }

    #[test]
    fn special_critical_damage_with_stain() {
        const SPELLS: [&'static str; 4] = [
            "HITFX_CRITICAL_WATER",
            "BURST_2",
            "SLOW_BULLET",
            "MATERIAL_WATER",
        ];

        let _ = simple_logger::SimpleLogger::new()
            .with_level(log::LevelFilter::Warn)
            .init();

        let crit = eval(&SPELLS);
        assert!(matches!(crit, CriticalDamage::DependentMaximal(_)));
    }

    #[test]
    fn probability_test() {
        let independent =
            |chance| CriticalDamage::Independent(HashMap::new(), chance).critical_probability();

        assert_eq!(independent(0), 0.0);
        assert_eq!(independent(1), 0.01);
        assert_eq!(independent(15), 0.15);
        assert_eq!(independent(100), 1.0);
        assert_eq!(independent(150), 1.0);
        assert_eq!(
            CriticalDamage::DependentMaximal(HashMap::new()).critical_probability(),
            1.0
        );
    }
}
