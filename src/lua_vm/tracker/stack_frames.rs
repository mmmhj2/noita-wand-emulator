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
pub struct ProjectileStackFrame {
    pub file: String
}

#[derive(Debug)]
pub enum TriggerType {
    Timer(i64),
    OnHit,
    Death
}

/// Stack frame for triggers
#[derive(Debug)]
pub struct TriggerStackFrame {
    pub trigger_type: TriggerType
}

#[derive(Debug)]
pub enum StackFrame {
    Action(ActionStackFrame),
    Projectile(ProjectileStackFrame),
    Trigger(TriggerStackFrame)
}
