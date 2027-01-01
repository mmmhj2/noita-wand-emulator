//! Damage report of a wand

use std::{collections::HashSet, path::Path};

use anyhow::bail;

use crate::{
    solver::{
        critical_damage::CriticalDamage, environ::Solver, nominal_damage::NominalDamage,
        projectile_lib::ProjectileLibrary, velocity_dependent_damage::MaximalVelocityDamage,
    },
    utils::call_graph::{
        call_tree::{CallTree, NodeId},
        stack_frames::{
            ProjectileGroupType,
            ProjectileStackFrame::{self, ProjectileStateGroup},
        },
    },
};

#[derive(Debug)]
pub struct ProjectileDamage {
    projectile: String,
    nominal: NominalDamage,
    critical: CriticalDamage,
    maximal_velocity: MaximalVelocityDamage,
}

impl ProjectileDamage {
    pub fn projectile(&self) -> &str {
        &self.projectile
    }

    pub fn nominal_damage(&self) -> &NominalDamage {
        &self.nominal
    }

    pub fn critical_damage(&self) -> &CriticalDamage {
        &self.critical
    }

    pub fn maximal_velocity_damage(&self) -> &MaximalVelocityDamage {
        &self.maximal_velocity
    }
}

#[derive(Debug)]
pub enum DamageReportNode {
    ProjectileGroup(ProjectileGroupType),
    Damage(ProjectileDamage),
}

pub type DamageCallTree = CallTree<DamageReportNode>;

#[derive(Debug)]
pub struct DamageReport {
    tree: DamageCallTree,
}

impl DamageReport {
    fn find_initial_group(tree: &CallTree<ProjectileStackFrame>) -> Option<NodeId> {
        tree.roots().iter().copied().find(|&root| {
            matches!(
                tree.data(root),
                ProjectileStackFrame::ProjectileStateGroup(ProjectileGroupType::Initial)
            )
        })
    }

    fn validate_groups(
        missing_projectiles: &mut Vec<String>,
        seen_missing: &mut HashSet<String>,
        projectile_lib: &ProjectileLibrary,
        projectile_tree: &CallTree<ProjectileStackFrame>,
        node: NodeId,
    ) -> Result<(), anyhow::Error> {
        if let ProjectileStackFrame::ProjectileStateGroup(group_type) = projectile_tree.data(node) {
            let mut has_spawn = false;
            let mut has_shot_state = false;

            for callee in projectile_tree.callee(node) {
                match projectile_tree.data(*callee) {
                    ProjectileStackFrame::ProjectileSpawn(projectile) => {
                        has_spawn = true;
                        if projectile_lib.query(Path::new(projectile)).is_none()
                            && seen_missing.insert(projectile.clone())
                        {
                            missing_projectiles.push(projectile.clone());
                        }
                    }
                    ProjectileStackFrame::ProjectileState(_) => {
                        has_shot_state = true;
                    }
                    ProjectileStackFrame::ProjectileStateGroup(_) => {}
                }
            }

            if has_spawn && !has_shot_state {
                bail!(
                    "cannot solve damage: projectile-state group {group_type:?} at node {node} \
                    has direct projectile spawns but no shot state"
                );
            }
        }

        for callee in projectile_tree.callee(node) {
            Self::validate_groups(
                missing_projectiles,
                seen_missing,
                projectile_lib,
                projectile_tree,
                *callee,
            )?;
        }

        Ok(())
    }

    fn append_group(
        report_tree: &mut CallTree<DamageReportNode>,
        projectile_lib: &ProjectileLibrary,
        projectile_tree: &CallTree<ProjectileStackFrame>,
        group_node: NodeId,
    ) -> Result<(), anyhow::Error> {
        if let ProjectileStateGroup(group_type) = projectile_tree.data(group_node) {
            report_tree.push(DamageReportNode::ProjectileGroup(group_type.clone()));
        } else {
            bail!("`group_node` does no refer to a projectile group.");
        }

        let result = (|| {
            let has_spawn = projectile_tree.callee(group_node).iter().any(|callee| {
                matches!(
                    projectile_tree.data(*callee),
                    ProjectileStackFrame::ProjectileSpawn(_)
                )
            });
            let solver = has_spawn
                .then(|| Solver::from_call_tree(projectile_lib, projectile_tree, group_node));

            for callee in projectile_tree.callee(group_node) {
                match projectile_tree.data(*callee) {
                    ProjectileStackFrame::ProjectileSpawn(projectile) => {
                        let Some(solver) = solver.as_ref() else {
                            bail!(
                                "cannot solve damage: projectile spawn at node {callee} \
                                is not inside a projectile-state group with a shot state"
                            );
                        };
                        let nominal = NominalDamage::solve(solver, projectile);
                        let critical = CriticalDamage::solve(solver, &nominal);
                        let maximal_velocity =
                            MaximalVelocityDamage::solve_with_critical(solver, projectile, &nominal, &critical)?;
                        let damage = ProjectileDamage {
                            projectile: projectile.clone(),
                            nominal,
                            critical,
                            maximal_velocity,
                        };

                        report_tree.push(DamageReportNode::Damage(damage));
                        let result = Self::append_spawned_groups(
                            report_tree,
                            projectile_lib,
                            projectile_tree,
                            *callee,
                        );
                        report_tree.pop();
                        result?;
                    }
                    ProjectileStackFrame::ProjectileStateGroup(_) => {
                        Self::append_group(report_tree, projectile_lib, projectile_tree, *callee)?;
                    }
                    ProjectileStackFrame::ProjectileState(_) => {}
                }
            }

            Ok(())
        })();

        report_tree.pop();
        result
    }

    fn append_spawned_groups(
        report_tree: &mut CallTree<DamageReportNode>,
        projectile_lib: &ProjectileLibrary,
        projectile_tree: &CallTree<ProjectileStackFrame>,
        spawn_node: NodeId,
    ) -> Result<(), anyhow::Error> {
        for callee in projectile_tree.callee(spawn_node) {
            match projectile_tree.data(*callee) {
                ProjectileStackFrame::ProjectileStateGroup(_) => {
                    Self::append_group(report_tree, projectile_lib, projectile_tree, *callee)?;
                }
                ProjectileStackFrame::ProjectileState(_) => {
                    Self::append_spawned_groups(
                        report_tree,
                        projectile_lib,
                        projectile_tree,
                        *callee,
                    )?;
                }
                ProjectileStackFrame::ProjectileSpawn(_) => {
                    bail!(
                        "cannot build damage report: projectile spawn at node {callee} \
                        is not contained directly in a projectile-state group"
                    );
                }
            }
        }

        Ok(())
    }

    /// Read the projectile call tree and generate the damage report.
    pub fn try_new(
        projectile_lib: &ProjectileLibrary,
        projectile_tree: &CallTree<ProjectileStackFrame>,
    ) -> Result<Self, anyhow::Error> {
        let initial_group = Self::find_initial_group(projectile_tree).ok_or_else(|| {
            anyhow::anyhow!("no initial projectile-state group was recorded for the shot")
        })?;

        let mut missing_projectiles = Vec::new();
        let mut seen_missing = HashSet::new();
        Self::validate_groups(
            &mut missing_projectiles,
            &mut seen_missing,
            projectile_lib,
            projectile_tree,
            initial_group,
        )?;
        if !missing_projectiles.is_empty() {
            let list = missing_projectiles
                .iter()
                .map(|name| format!("`{name}`"))
                .collect::<Vec<_>>()
                .join(", ");
            bail!(
                "missing required projectile definition(s) in the supplied projectile library: {list}"
            );
        }

        let mut tree = CallTree::new();
        Self::append_group(&mut tree, projectile_lib, projectile_tree, initial_group)?;

        Ok(Self { tree })
    }

    pub fn tree(&self) -> &DamageCallTree {
        &self.tree
    }
    pub fn take(self) -> DamageCallTree {
        self.tree
    }
}

#[cfg(test)]
mod test {
    use std::borrow::Cow;

    use super::*;
    use crate::{
        driver::wand_generator::{Spell, WandGenerator},
        lua_vm::LuaVM,
        solver::damages::{DamageTypes, HasDamageByTypes},
        utils::{call_graph::stack_frames::ProjectileGroupType, table::shot_state::ShotState},
    };

    const LIGHT_BULLET: &str = "data/entities/projectiles/deck/light_bullet.xml";

    fn load_projectile_library() -> ProjectileLibrary {
        ProjectileLibrary::parse(Path::new("./resources")).unwrap()
    }

    fn execute_spells(spells: &[&'static str]) -> LuaVM {
        let vm = LuaVM::try_new(Path::new("./resources")).unwrap();
        let spells = spells.iter().map(|name| Spell::new(Cow::Borrowed(*name)));
        WandGenerator::new()
            .with_spells(spells)
            .build_chunk(&vm.get_vm())
            .exec()
            .unwrap();
        vm.get_vm()
            .load("_start_shot(99999)\n_draw_actions_for_shot(true)\n")
            .exec()
            .unwrap();
        vm
    }

    #[test]
    fn reports_triggered_spawns_in_nested_groups() {
        let vm = execute_spells(&["LIGHT_BULLET_TRIGGER", "LIGHT_BULLET"]);
        let projectile_lib = load_projectile_library();
        let projectile_tree = vm
            .get_tracker()
            .get_projectile_stack_tracker()
            .get_call_tree();
        let report = DamageReport::try_new(&projectile_lib, &projectile_tree).unwrap();

        let mut group_depths = Vec::new();
        let mut damage_nodes = Vec::new();
        report
            .tree
            .depth_first_traversal_mut(|node, depth| match node {
                DamageReportNode::ProjectileGroup(_) => group_depths.push(depth),
                DamageReportNode::Damage(damage) => {
                    damage_nodes.push((depth, damage.projectile.clone()));
                }
            });

        assert_eq!(group_depths, vec![0, 2]);
        assert_eq!(
            damage_nodes
                .iter()
                .map(|(depth, name)| (*depth, name.as_str()))
                .collect::<Vec<_>>(),
            vec![(1, LIGHT_BULLET), (3, LIGHT_BULLET)]
        );
    }

    #[test]
    fn solves_each_spawn_with_its_own_group() {
        let projectile_lib = load_projectile_library();
        let mut tree = CallTree::new();

        tree.push(ProjectileStackFrame::ProjectileStateGroup(
            ProjectileGroupType::Initial,
        ));
        tree.push(ProjectileStackFrame::ProjectileState(ShotState::default()));
        tree.pop();
        tree.push(ProjectileStackFrame::ProjectileSpawn(
            LIGHT_BULLET.to_owned(),
        ));
        tree.push(ProjectileStackFrame::ProjectileStateGroup(
            ProjectileGroupType::TriggerHitWorld,
        ));
        let mut triggered_state = ShotState::default();
        triggered_state.damage_projectile_add = 2.0;
        tree.push(ProjectileStackFrame::ProjectileState(triggered_state));
        tree.pop();
        tree.push(ProjectileStackFrame::ProjectileSpawn(
            LIGHT_BULLET.to_owned(),
        ));
        tree.pop();
        tree.pop();
        tree.pop();
        tree.pop();

        let report = DamageReport::try_new(&projectile_lib, &tree).unwrap();
        let mut nominal_damages = Vec::new();
        report.tree.depth_first_traversal_mut(|node, _| {
            if let DamageReportNode::Damage(damage) = node {
                nominal_damages.push(damage.nominal.get_damage(DamageTypes::Projectile));
            }
        });

        assert_eq!(nominal_damages.len(), 2);
        assert!(
            (nominal_damages[1] - nominal_damages[0] - 2.0).abs() < f64::EPSILON,
            "the triggered spawn should use its own shot state: {nominal_damages:?}"
        );
    }

    #[test]
    fn reports_missing_definitions_from_nested_groups_together() {
        let projectile_lib = load_projectile_library();
        let missing_parent = "data/entities/projectiles/deck/missing_parent.xml";
        let missing_child = "data/entities/projectiles/deck/missing_child.xml";
        let mut tree = CallTree::new();

        tree.push(ProjectileStackFrame::ProjectileStateGroup(
            ProjectileGroupType::Initial,
        ));
        tree.push(ProjectileStackFrame::ProjectileState(ShotState::default()));
        tree.pop();
        tree.push(ProjectileStackFrame::ProjectileSpawn(
            missing_parent.to_owned(),
        ));
        tree.push(ProjectileStackFrame::ProjectileStateGroup(
            ProjectileGroupType::TriggerHitWorld,
        ));
        tree.push(ProjectileStackFrame::ProjectileState(ShotState::default()));
        tree.pop();
        tree.push(ProjectileStackFrame::ProjectileSpawn(
            missing_child.to_owned(),
        ));
        tree.pop();
        tree.pop();
        tree.pop();
        tree.pop();

        let error = DamageReport::try_new(&projectile_lib, &tree).unwrap_err();
        let message = error.to_string();

        assert!(message.contains(missing_parent), "{message}");
        assert!(message.contains(missing_child), "{message}");
    }

    #[test]
    fn rejects_spawn_without_a_shot_state_in_a_nested_group() {
        let projectile_lib = load_projectile_library();
        let mut tree = CallTree::new();

        tree.push(ProjectileStackFrame::ProjectileStateGroup(
            ProjectileGroupType::Initial,
        ));
        tree.push(ProjectileStackFrame::ProjectileState(ShotState::default()));
        tree.pop();
        tree.push(ProjectileStackFrame::ProjectileSpawn(
            LIGHT_BULLET.to_owned(),
        ));
        tree.push(ProjectileStackFrame::ProjectileStateGroup(
            ProjectileGroupType::TriggerDeath,
        ));
        tree.push(ProjectileStackFrame::ProjectileSpawn(
            LIGHT_BULLET.to_owned(),
        ));
        tree.pop();
        tree.pop();
        tree.pop();
        tree.pop();

        let error = DamageReport::try_new(&projectile_lib, &tree).unwrap_err();
        let message = error.to_string();

        assert!(message.contains("TriggerDeath"), "{message}");
        assert!(message.contains("no shot state"), "{message}");
    }
}
