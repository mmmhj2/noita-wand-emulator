//! Tracker and logger for Lua global states such as the stack frame.

use std::rc::Rc;

use crate::lua_vm::tracker::{
    draw_statistics_tracker::DrawStatisticsTracker, stack_tracker::{ActionStackTracker, ProjectileStackTracker},
};

mod stack_tracker;
mod draw_statistics_tracker;

#[derive(Debug)]
struct TrackerImpl {
    pub action_stack: ActionStackTracker,
    pub projectile_stack: ProjectileStackTracker,
    pub draw_statistics: DrawStatisticsTracker,
}

#[derive(Debug, Clone)]
pub struct Tracker {
    inner: Rc<TrackerImpl>,
}

impl Tracker {
    pub fn new() -> Self {
        Self {
            inner: TrackerImpl {
                action_stack: ActionStackTracker::new(),
                projectile_stack: ProjectileStackTracker::new(),
                draw_statistics: DrawStatisticsTracker::new()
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

    pub fn get_draw_statistics_tracker(&self) -> &DrawStatisticsTracker {
        &self.inner.draw_statistics
    }

    /// Discard all calls recorded by previous shots.
    pub fn reset(&self) {
        self.inner.action_stack.reset();
        self.inner.projectile_stack.reset();
        self.inner.draw_statistics.reset();
    }
}
