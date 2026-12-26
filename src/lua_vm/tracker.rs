//! Tracker and logger for Lua global states such as the stack frame.

use std::sync::Arc;

use crate::lua_vm::tracker::action_stack_tracker::ActionStackTracker;

mod action_stack_tracker;

#[derive(Debug)]
struct TrackerImpl {
    stack: ActionStackTracker
}

#[derive(Debug, Clone)]
pub struct Tracker {
    inner: Arc<TrackerImpl>
}
