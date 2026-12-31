//! Types for stack frames

use crate::utils::table::shot_state::ShotState;

/// Stack frame for actions or spells
#[derive(Debug)]
pub struct ActionStackFrame {
    pub id: String,
    pub recursion_level: Option<i64>,
    pub iteration: Option<i64>,
}

/// Stack frame for projectiles
#[derive(Debug)]
pub struct ProjectileSpawnStackFrame {
    pub file: String,
}

/// Stack frame for triggers
#[derive(Debug)]
pub enum ProjectileStateGroupStackFrame {
    TriggerTimer(i64),
    TriggerHitWorld,
    TriggerDeath,
    /// Projectile shot state group created by calling `_draw_actions_for_shot`
    Initial,
}

#[derive(Debug)]
pub struct ProjectileStateStackFrame {
    pub shot_state: ShotState,
}

#[derive(Debug)]
pub enum ProjectileStackFrame {
    ProjectileSpawn(ProjectileSpawnStackFrame),
    ProjectileStateGroup(ProjectileStateGroupStackFrame),
    ProjectileState(ProjectileStateStackFrame),
}
