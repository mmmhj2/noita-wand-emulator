//! Tracker and logger for Lua global states such as the stack frame.

use std::sync::Arc;

use crate::lua_vm::tracker::{action_stack_tracker::ActionStackTracker, projectile_stack_tracker::ProjectileStackTracker};

mod action_stack_tracker;
mod projectile_stack_tracker;
mod call_graph;

pub mod stack_frames;

#[derive(Debug)]
struct TrackerImpl {
    pub action_stack: ActionStackTracker,
    pub projectile_stack: ProjectileStackTracker
}

#[derive(Debug, Clone)]
pub struct Tracker {
    inner: Arc<TrackerImpl>
}

impl Tracker {
    pub fn new() -> Self {
        Self {
            inner: TrackerImpl {
                action_stack: ActionStackTracker::new(),
                projectile_stack: ProjectileStackTracker::new()
            }.into()
        }
    }

    pub fn get_action_stack_tracker(&self) -> &ActionStackTracker {
        &self.inner.action_stack
    }

    pub fn get_projectile_stack_tracker(&self) -> &ProjectileStackTracker {
        &self.inner.projectile_stack
    }
}
