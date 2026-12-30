//! Environment of solver

use std::{cell::OnceCell, collections::HashMap, path::PathBuf};

use crate::{solver::{damages::DamageTypes, projectile_definition::ProjectileComponentDefinition, projectile_lib::ProjectileLibrary}, utils::{call_graph::{call_tree::{CallTree, NodeId}, stack_frames::ProjectileStackFrame}, table::shot_state::ShotState}};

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
            shot_state: shot_state.take()
                .expect("each projectile group should have at least one shot state"),
            // TODO: determine stain state.
            stain: Default::default()
        }
    }

    fn add_damage(damages_by_type:&mut HashMap<DamageTypes, f64>, damage: f64, damage_type: DamageTypes) {
        use std::collections::hash_map::Entry;
        if damage > 0.0 {
            match damages_by_type.entry(damage_type) {
                Entry::Occupied(mut o) => {
                    o.insert(o.get() + damage);
                },
                Entry::Vacant(v) => {
                    v.insert_entry(damage);
                },
            }
        }
        
    }

    pub fn get_projectile_lib(&self) -> &ProjectileLibrary { &self.projectile_lib }
    pub fn get_shot_state(&self) -> &ShotState { &self.shot_state }


    /// Get the definition of a projectile.
    /// 
    /// Shorthand for `self.get_projectile_lib().query(name)`.
    pub fn get_projectile(&self, name: &str) -> Option<&ProjectileComponentDefinition> {
        self.projectile_lib.query(&PathBuf::from(name))
    }
}

