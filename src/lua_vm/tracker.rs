//! Tracker and logger for Lua global states such as the stack frame.

use std::sync::Arc;

use crate::lua_vm::tracker::stack_tracker::StackTracker;

mod stack_tracker;
mod call_graph;
pub mod stack_frames;

#[derive(Debug)]
struct TrackerImpl {
    pub stack: StackTracker
}

#[derive(Debug, Clone)]
pub struct Tracker {
    inner: Arc<TrackerImpl>
}

impl Tracker {
    pub fn new() -> Self {
        Self {
            inner: TrackerImpl {
                stack: StackTracker::new()
            }.into()
        }
    }

    pub fn get_action_stack_tracker(&self) -> &StackTracker {
        &self.inner.stack
    }
}
