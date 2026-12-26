//! Tracker and logger for Lua global states such as the stack frame.

use std::sync::Arc;

use crate::lua_vm::tracker::action_stack_tracker::ActionStackTracker;

mod action_stack_tracker;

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

    pub fn push(
        &self,
        id: &str,
        recursion_level: Option<i64>,
        iteration: Option<i64>
    ) {
        self.inner.stack.push(id, recursion_level, iteration);
    }

    pub fn pop(&self) {
        self.inner.stack.pop();
    }
}
