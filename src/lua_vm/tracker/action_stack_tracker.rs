//! Tracker for action call stacks

use std::{cell::{Ref, RefCell}, collections::VecDeque, fmt::format, rc::{Rc, Weak}};

use crate::lua_vm::tracker::call_graph::CallTree;

#[derive(Debug)]
pub struct ActionStackFrame {
    pub id: String,
    pub recursion_level: Option<i64>,
    pub iteration: Option<i64>,
}

#[derive(Debug)]
pub struct ActionStackTracker {
    current_state: RefCell<CallTree<ActionStackFrame>>
}

impl ActionStackTracker {
    pub fn new() -> Self {
        Self {
            current_state: CallTree::new().into()
        }
    }

    /// Push a stack frame into the action tracker.
    /// 
    /// Returns a RAII guard that pops the stack when dropped.
    #[must_use]
    pub fn push(
        &'_ self,
        id: &str,
        recursion_level: Option<i64>,
        iteration: Option<i64>
    ) -> ActionStackTrackerGuard<'_> {
        self.current_state.borrow_mut().push(
            ActionStackFrame { id: id.to_string(), recursion_level, iteration }
        );

        ActionStackTrackerGuard::new(self)
    }

    /// Pop the item from the action stack.
    /// 
    /// If current action is the root action, its call tree will be saved
    pub fn pop(&self) {
        self.current_state.borrow_mut().pop();
    }

    pub fn get_call_tree(&self) -> Ref<'_, CallTree<ActionStackFrame>> {
        self.current_state.borrow()
    }
}

pub struct ActionStackTrackerGuard<'a> {
    tracker: &'a ActionStackTracker
}

impl <'a> ActionStackTrackerGuard<'a> {
    pub fn new(
        tracker: &'a ActionStackTracker
    ) -> Self {
        Self { tracker }
    }
}

impl <'a> Drop for ActionStackTrackerGuard<'a> {
    fn drop(&mut self) {
        self.tracker.pop();
    }
}
