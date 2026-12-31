//! Environment of solver

use std::{cell::OnceCell, collections::HashMap, path::PathBuf};

use crate::{
    solver::{
        damages::DamageTypes, projectile_definition::ProjectileComponentDefinition,
        projectile_lib::ProjectileLibrary,
    },
    utils::{
        call_graph::{
            call_tree::{CallTree, NodeId},
            stack_frames::ProjectileStackFrame,
        },
        table::shot_state::{self, ShotState},
    },
};

/// Whether the entity hit is assume to be stained by a certain material or not.
///
/// Affect evaluation of *Critical On Bloody Enemies* etc.
#[derive(Debug)]
pub struct MaterialStainConfig {
    pub water: bool,
    pub blood: bool,
    pub oil: bool,
    pub fire: bool,
}

impl Default for MaterialStainConfig {
    fn default() -> Self {
        Self {
            water: false,
            blood: false,
            oil: false,
            fire: false,
        }
    }
}

impl MaterialStainConfig {
    pub fn any(&self) -> bool {
        self.water & self.blood & self.oil & self.fire
    }
}

/// Contains environment for solvers
#[derive(Debug)]
pub struct Solver {
    projectile_lib: ProjectileLibrary,
    shot_state: ShotState,
    stain: MaterialStainConfig,
}

impl Solver {
    fn determine_stain_state(
        call_tree: &CallTree<ProjectileStackFrame>,
        group_node: NodeId,
        shot_state: &ShotState,
    ) -> MaterialStainConfig {
        assert!(matches!(
            call_tree.data(group_node),
            ProjectileStackFrame::ProjectileStateGroup(..)
        ));

        let mut material_stain_config = MaterialStainConfig::default();

        // First scan `trail_material`
        if shot_state.trail_material_amount > 0 {
            let trail_materials = shot_state.trail_material.split(',');

            for material in trail_materials {
                match material {
                    "water" => material_stain_config.water = true,
                    "blood" => material_stain_config.blood = true,
                    "oil" => material_stain_config.oil = true,
                    "fire" => material_stain_config.fire = true,
                    _ => {}
                }
            }
        }

        // Then scan all projectiles for material projectile.
        for callee in call_tree.callee(group_node) {
            match call_tree.data(*callee) {
                ProjectileStackFrame::ProjectileSpawn(s) => {
                    let name = &s.file;

                    if name.ends_with("material_water.xml") {
                        material_stain_config.water = true;
                    } else if name.ends_with("material_blood.xml") {
                        material_stain_config.blood = true;
                    } else if name.ends_with("material_oil.xml") {
                        material_stain_config.oil = true;
                    }
                }
                _ => {}
            }
        }

        material_stain_config
    }

    /// Derive an environment from a projectile group.
    ///
    /// `group_node` should point to the stack frame representing the projectile
    /// group.
    pub fn from_call_tree(
        projectile_lib: &ProjectileLibrary,
        call_tree: &CallTree<ProjectileStackFrame>,
        group_node: NodeId,
    ) -> Self {
        assert!(matches!(
            call_tree.data(group_node),
            ProjectileStackFrame::ProjectileStateGroup(..)
        ));

        let mut shot_state: OnceCell<ShotState> = OnceCell::new();
        for callee in call_tree.callee(group_node) {
            match call_tree.data(*callee) {
                ProjectileStackFrame::ProjectileState(projectile_state_stack_frame) => {
                    let res = shot_state.set(projectile_state_stack_frame.shot_state.clone());
                    if res.is_err() {
                        log::warn!(
                            "Multiple shot states found in a single projectile group. Only the first one is used."
                        );
                    }
                }
                _ => {}
            }
        }
        let shot_state = shot_state
            .take()
            .expect("each projectile group should have at least one shot state");
        let stain = Self::determine_stain_state(call_tree, group_node, &shot_state);

        Self {
            projectile_lib: projectile_lib.clone(),
            shot_state,
            stain,
        }
    }

    pub fn get_projectile_lib(&self) -> &ProjectileLibrary {
        &self.projectile_lib
    }
    pub fn get_shot_state(&self) -> &ShotState {
        &self.shot_state
    }
    pub fn get_material_stain_config(&self) -> &MaterialStainConfig {
        &self.stain
    }

    /// Get the definition of a projectile.
    ///
    /// Shorthand for `self.get_projectile_lib().query(name)`.
    pub fn get_projectile(&self, name: &str) -> Option<&ProjectileComponentDefinition> {
        self.projectile_lib.query(&PathBuf::from(name))
    }
}
