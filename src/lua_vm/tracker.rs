//! Tracker and logger for Lua global states such as the stack frame.

use std::sync::Arc;

use crate::lua_vm::tracker::{
    stack_tracker::ActionStackTracker, stack_tracker::ProjectileStackTracker,
};

mod stack_tracker;

#[derive(Debug)]
struct TrackerImpl {
    pub action_stack: ActionStackTracker,
    pub projectile_stack: ProjectileStackTracker,
}

#[derive(Debug, Clone)]
pub struct Tracker {
    inner: Arc<TrackerImpl>,
}

impl Tracker {
    pub fn new() -> Self {
        Self {
            inner: TrackerImpl {
                action_stack: ActionStackTracker::new(),
                projectile_stack: ProjectileStackTracker::new(),
            }
            .into(),
        }
    }

    pub fn get_action_stack_tracker(&self) -> &ActionStackTracker {
        &self.inner.action_stack
    }

    pub fn get_projectile_stack_tracker(&self) -> &ProjectileStackTracker {
        &self.inner.projectile_stack
    }

    /// Discard all calls recorded by previous shots.
    pub fn reset(&self) {
        self.inner.action_stack.reset();
        self.inner.projectile_stack.reset();
    }
}
