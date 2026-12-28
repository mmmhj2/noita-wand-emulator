//! Types for stack frames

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
    pub file: String
}

/// Stack frame for triggers
#[derive(Debug)]
pub enum ProjectileStateGroupStackFrame {
    Timer(i64),
    HitWorld,
    Death,
    Initial
}

#[derive(Debug)]
pub struct ProjectileStateStackFrame {}

#[derive(Debug)]
pub enum ProjectileStackFrame {
    ProjectileSpawn(ProjectileSpawnStackFrame),
    ProjectileStateGroup(ProjectileStateGroupStackFrame),
    ProjectileState(ProjectileStateStackFrame)
}
