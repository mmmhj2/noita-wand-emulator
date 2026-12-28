//! Tracker and logger for Lua global states such as the stack frame.

use std::sync::Arc;

use crate::lua_vm::tracker::action_stack_tracker::ActionStackTracker;

mod action_stack_tracker;
mod call_graph;
pub mod stack_frames;

#[derive(Debug)]
struct TrackerImpl {
    pub stack: ActionStackTracker
}

#[derive(Debug, Clone)]
pub struct Tracker {
    inner: Arc<TrackerImpl>
}

impl Tracker {
    pub fn new() -> Self {
        Self {
            inner: TrackerImpl {
                stack: ActionStackTracker::new()
            }.into()
        }
    }

    pub fn get_action_stack_tracker(&self) -> &ActionStackTracker {
        &self.inner.stack
    }
}
