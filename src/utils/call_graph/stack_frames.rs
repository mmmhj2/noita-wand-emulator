//! Types for stack frames

use crate::utils::table::shot_state::ShotState;

/// Stack frame for actions or spells
#[derive(Debug)]
pub struct ActionStackFrame {
    pub id: String,
    pub recursion_level: Option<i64>,
    pub iteration: Option<i64>,
    pub dont_draw_actions: bool,
}

/// Stack frame for triggers
#[derive(Debug, Clone, Copy)]
pub enum ProjectileGroupType {
    TriggerTimer(i64),
    TriggerHitWorld,
    TriggerDeath,
    /// Projectile shot state group created by calling `_draw_actions_for_shot`
    Initial,
}

#[derive(Debug)]
pub enum ProjectileStackFrame {
    ProjectileSpawn(String),
    ProjectileStateGroup(ProjectileGroupType),
    ProjectileState(ShotState),
}
