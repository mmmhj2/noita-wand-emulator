//! Read-only batch measurements built on top of the regular damage report.

use anyhow::{Context, bail};

use crate::{
    driver::{
        damage_report::{DamageReportNode, ProjectileDamage},
        orchestrator::OrchestratorEvalToken,
    },
    solver::{
        damages::{DamageTypes, HasDamageByTypes},
    },
    utils::{
        call_graph::{
            call_tree::{CallTree, NodeId},
            stack_frames::{ProjectileGroupType, ProjectileStackFrame},
        },
        table::shot_state::ShotState,
    },
};

/// Metrics for one emulated first shot, ready to be written as one CSV row.
#[derive(Debug)]
pub struct WandMetrics {
    mana_cost: f64,
    reload_time: i64,
    attempted_reccheck: usize,
    failed_reccheck: usize,
    projectiles: usize,
    projectiles_full: usize,
    total_explosions: usize,
    max_explosion_radius: f64,
    nominal: [f64; DamageTypes::COUNT],
    special_critical: bool,
    expected: [f64; DamageTypes::COUNT],
    velocity_projectile_base: f64,
    velocity_projectile: f64,
}

impl WandMetrics {

    fn expected_value(nominal: f64, critical: f64, probability: f64) -> f64 {
        if probability >= 1.0 {
            critical
        } else if probability <= 0.0 {
            nominal
        } else {
            nominal + probability * (critical - nominal)
        }
    }

    fn ensure_finite(value: f64, field: &str) -> anyhow::Result<()> {
        if !value.is_finite() {
            bail!("computed {field} is not finite");
        }
        Ok(())
    }


    fn is_initial_group(tree: &CallTree<ProjectileStackFrame>, node: NodeId) -> bool {
        matches!(
            tree.data(node),
            ProjectileStackFrame::ProjectileStateGroup(ProjectileGroupType::Initial)
        )
    }

    fn first_shot_state<'a>(
        tree: &'a CallTree<ProjectileStackFrame>,
        group: NodeId,
    ) -> Option<&'a ShotState> {
        tree.callee(group)
            .iter()
            .find_map(|&callee| match tree.data(callee) {
                ProjectileStackFrame::ProjectileState(state) => Some(state),
                _ => None,
            })
    }

    fn find_special_critical(tree: &CallTree<ProjectileStackFrame>, node: NodeId) -> bool {
        let found_in_group = matches!(
            tree.data(node),
            ProjectileStackFrame::ProjectileStateGroup(_)
        ) && tree
            .callee(node)
            .iter()
            .any(|&callee| matches!(tree.data(callee), ProjectileStackFrame::ProjectileSpawn(_)))
            && Self::first_shot_state(tree, node)
                .is_some_and(Self::has_special_critical_modifier);

        found_in_group
            || tree
                .callee(node)
                .iter()
                .any(|&callee| Self::find_special_critical(tree, callee))
    }

    fn has_special_critical_modifier(state: &ShotState) -> bool {
        // Keep in sync with the modifiers recognized by
        // `CriticalDamage::count_modifiers` in `solver::critical_damage`.
        const SPECIAL_ENTITIES: [&str; 4] = [
            "hitfx_burning_critical_hit.xml",
            "hitfx_critical_water.xml",
            "hitfx_critical_oil.xml",
            "hitfx_critical_blood.xml",
        ];

        state
            .extra_entities
            .split(',')
            .any(|entity| SPECIAL_ENTITIES.iter().any(|name| entity.ends_with(name)))
    }

    fn add_damage(
        nominal_total: &mut [f64; DamageTypes::COUNT],
        expected_total: &mut [f64; DamageTypes::COUNT],
        damage: &ProjectileDamage,
    ) {
        let nominal = damage.nominal_damage();
        let critical = damage.critical_damage();
        let probability = critical.critical_probability();

        for damage_type in DamageTypes::iter() {
            let index = damage_type.index();
            let nominal_value = nominal.get_damage(damage_type);
            let critical_value = critical.get_damage(damage_type);
            nominal_total[index] += nominal_value;
            expected_total[index] += Self::expected_value(nominal_value, critical_value, probability);
        }
    }

    /// Measure a completed evaluation without changing the emulation state.
    pub fn from_evaluation(eval: &OrchestratorEvalToken<'_>) -> anyhow::Result<Self> {
        let report = eval
            .generate_damage_report()
            .context("failed to build the damage report")?;
        let tracker = eval.get_tracker();
        let projectile_tree = tracker.get_projectile_stack_tracker().get_call_tree();
        let initial_group = projectile_tree
            .roots()
            .iter()
            .copied()
            .find(|&root| Self::is_initial_group(&projectile_tree, root))
            .context("no initial projectile-state group was recorded for the shot")?;

        let mut reload_time = None;
        let mut projectiles = 0;
        for &callee in projectile_tree.callee(initial_group) {
            match projectile_tree.data(callee) {
                ProjectileStackFrame::ProjectileState(state) if reload_time.is_none() => {
                    reload_time = Some(state.reload_time);
                }
                ProjectileStackFrame::ProjectileSpawn(_) => projectiles += 1,
                _ => {}
            }
        }

        let special_critical = Self::find_special_critical(&projectile_tree, initial_group);

        let mut nominal = [0.0; DamageTypes::COUNT];
        let mut expected = [0.0; DamageTypes::COUNT];
        let mut velocity_projectile = 0.0;
        let mut velocity_projectile_base = 0.0;
        let mut projectiles_full = 0;
        let mut total_explosions = 0;
        let mut max_explosion_radius = 0.0f64;

        report.tree().depth_first_traversal_mut(|node, _| {
            let DamageReportNode::Damage(damage) = node else {
                return;
            };

            projectiles_full += 1;
            Self::add_damage(&mut nominal, &mut expected, damage);

            if let Some(explosion) = &damage.nominal_damage().explosion {
                if (explosion.damage > 0.0) & (explosion.radius > 0.0) {
                    total_explosions += 1;
                    max_explosion_radius = max_explosion_radius.max(explosion.radius);
                }
            }

            let velocity_contribution = damage.maximal_velocity_damage().velocity_contribution();
            
            if velocity_contribution > 0.0 {
                let nominal_value = damage.nominal_damage().get_damage(DamageTypes::Projectile);
                let critical_value = damage.critical_damage().get_damage(DamageTypes::Projectile);
                let probability = damage.critical_damage().critical_probability();

                velocity_projectile_base += Self::expected_value(nominal_value, critical_value, probability);
                velocity_projectile += damage.maximal_velocity_damage().velocity_contribution();
            }
        });

        let mana_cost = eval.get_mana_cost();
        Self::ensure_finite(mana_cost, "mana cost")?;
        Self::ensure_finite(velocity_projectile, "velocity projectile damage")?;
        for damage_type in DamageTypes::iter() {
            let index = damage_type.index();
            Self::ensure_finite(
                nominal[index],
                &format!("nominal {} damage", damage_type.name()),
            )?;
            Self::ensure_finite(
                expected[index],
                &format!("expected {} damage", damage_type.name()),
            )?;
        }

        let attempted_reccheck = tracker.get_draw_statistics_tracker().get_attempted_reccheck();
        let failed_reccheck = tracker.get_draw_statistics_tracker().get_failed_reccheck();

        Ok(Self {
            mana_cost,
            reload_time: reload_time.unwrap_or(0),
            attempted_reccheck,
            failed_reccheck,
            projectiles,
            projectiles_full,
            total_explosions,
            max_explosion_radius,
            nominal,
            special_critical,
            expected,
            velocity_projectile_base,
            velocity_projectile,
        })
    }

    /// The CSV header shared by every batch output.
    pub fn csv_header() -> String {
        let mut columns = vec![
            "mana_cost".to_owned(),
            "reload_time".to_owned(),
            "attempted_reccheck".to_owned(),
            "failed_reccheck".to_owned(),
            "projectiles".to_owned(),
            "projectiles_full".to_owned(),
            "total_explosions".to_owned(),
            "max_explosion_radius".to_owned(),
        ];
        for damage_type in DamageTypes::iter() {
            columns.push(format!("nominal_{}", damage_type.name()));
        }
        columns.push("special_critical".to_owned());
        for damage_type in DamageTypes::iter() {
            columns.push(format!("expected_{}", damage_type.name()));
        }
        columns.push("velocity_projectile_base".to_owned());
        columns.push("velocity_projectile".to_owned());
        columns.join(",")
    }

    /// Render this measurement as one CSV record, without a trailing newline.
    pub fn csv_row(&self) -> String {
        let mut columns = vec![
            self.mana_cost.to_string(),
            self.reload_time.to_string(),
            self.attempted_reccheck.to_string(),
            self.failed_reccheck.to_string(),
            self.projectiles.to_string(),
            self.projectiles_full.to_string(),
            self.total_explosions.to_string(),
            self.max_explosion_radius.to_string(),
        ];
        for damage_type in DamageTypes::iter() {
            columns.push(self.nominal[damage_type.index()].to_string());
        }
        columns.push(if self.special_critical {
            "1".to_owned()
        } else {
            "0".to_owned()
        });
        for damage_type in DamageTypes::iter() {
            columns.push(self.expected[damage_type.index()].to_string());
        }
        columns.push(self.velocity_projectile_base.to_string());
        columns.push(self.velocity_projectile.to_string());
        columns.join(",")
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expected_value_interpolates_and_preserves_endpoints() {
        assert_eq!(WandMetrics::expected_value(10.0, 20.0, 0.0), 10.0);
        assert_eq!(WandMetrics::expected_value(10.0, 20.0, 0.15), 11.5);
        assert_eq!(WandMetrics::expected_value(10.0, 20.0, 1.0), 20.0);
    }

    #[test]
    fn special_critical_detection_matches_solver_suffixes() {
        for entity in [
            "hitfx_burning_critical_hit.xml",
            "hitfx_critical_water.xml",
            "hitfx_critical_oil.xml",
            "hitfx_critical_blood.xml",
        ] {
            let mut state = ShotState::default();
            state.extra_entities = format!("data/entities/other.xml,{entity}");
            assert!(WandMetrics::has_special_critical_modifier(&state), "{entity}");
        }

        let mut state = ShotState::default();
        state.extra_entities = "data/entities/other.xml".to_owned();
        assert!(!WandMetrics::has_special_critical_modifier(&state));
    }
}
