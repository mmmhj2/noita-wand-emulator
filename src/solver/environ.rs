//! Environment of solver

use std::{cell::OnceCell, collections::HashMap, path::PathBuf};

use crate::{solver::{damages::NominalDamage, projectile_lib::ProjectileLibrary}, utils::{call_graph::{call_tree::{CallTree, NodeId}, stack_frames::ProjectileStackFrame}, table::shot_state::ShotState}};

/// Whether the entity hit is assume to be stained by a certain material or not.
/// 
/// Affect evaluation of *Critical On Bloody Enemies* etc.
#[derive(Debug)]
pub struct MaterialStainConfig {
    pub water: bool,
    pub blood: bool,
    pub oil: bool,
    pub fire: bool
}

impl Default for MaterialStainConfig {
    fn default() -> Self {
        Self {
            water: false,
            blood: false,
            oil: false,
            fire: false
        }
    }
}

/// Contains environment for solvers
#[derive(Debug)]
pub struct Solver {
    projectile_lib: ProjectileLibrary,
    shot_state: ShotState,
    stain: MaterialStainConfig
}

impl Solver {
    /// Derive an environment from a projectile group.
    /// 
    /// `group_node` should point to the stack frame representing the projectile
    /// group.
    pub fn from_call_tree(
        projectile_lib: &ProjectileLibrary,
        call_tree: &CallTree<ProjectileStackFrame>,
        group_node: NodeId
    ) -> Self {
        assert!(matches!(call_tree.data(group_node), ProjectileStackFrame::ProjectileStateGroup(..)));

        let mut shot_state: OnceCell<ShotState> = OnceCell::new();
        for callee in call_tree.callee(group_node) {
            match call_tree.data(*callee) {
                ProjectileStackFrame::ProjectileState(projectile_state_stack_frame) => {
                    let res = shot_state.set(projectile_state_stack_frame.shot_state.clone());
                    if res.is_err() {
                        log::warn!("Multiple shot states found in a single projectile group. Only the first one is used.");
                    }
                },
                _ => {}
            }
        }

        Self {
            projectile_lib: projectile_lib.clone(),
            shot_state: shot_state.take().expect("each projectile group should have at least one shot state"),
            // TODO: determine stain state.
            stain: Default::default()
        }
    }

    /// Solve the nominal damage of a given projectile.
    /// 
    /// The call tree and projectile node can differ from the one used for
    /// setting up the environment. This makes it possible to experiment with
    /// wands impossible in the game.
    pub fn solve_nominal(
        &self,
        call_tree: &CallTree<ProjectileStackFrame>,
        projectile_node: NodeId
    ) -> NominalDamage {
        if self.shot_state.damage_null_all > 0.0 {
            log::warn!("This projectile has possible null damage. Currently nominal damage solver will always return 0 in this case.");
            return NominalDamage { damage_by_types: HashMap::new(), explosion: None };
        }

        let projectile_file = PathBuf::from(
            match call_tree.data(projectile_node) {
                ProjectileStackFrame::ProjectileSpawn(sf) => &sf.file,
                _ => panic!("NodeId should refer to a projectile spawn frame")
            }
        );

        log::info!("Using projectile file: {}", projectile_file.to_string_lossy());
        let projectile_config = self.projectile_lib
            .query(&projectile_file)
            .expect("projectile file should present");

        let nominal_damage = NominalDamage {
            damage_by_types: projectile_config.damage_by_types.clone(),
            explosion: projectile_config.explosion.clone()
        };
        
        nominal_damage
    }
}

