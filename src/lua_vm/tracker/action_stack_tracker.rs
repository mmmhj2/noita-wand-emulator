//! Tracker for action call stacks

use std::{cell::{Ref, RefCell}, collections::VecDeque, fmt::format, rc::{Rc, Weak}};

use crate::lua_vm::tracker::{call_graph::CallTree, stack_frames::{ActionStackFrame, ProjectileStackFrame}};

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
        frame: ActionStackFrame
    ) -> ActionStackTrackerGuard<'_> {
        self.current_state.borrow_mut().push(frame);
        ActionStackTrackerGuard::new(self)
    }

    pub unsafe fn push_raw(&self, frame: ActionStackFrame) {
        self.current_state.borrow_mut().push(frame);
    }

    /// Pop the item from the action stack.
    /// 
    /// If current action is the root action, its call tree will be saved
    pub unsafe fn pop(&self) {
        self.current_state.borrow_mut().pop();
    }

    pub unsafe fn pop_with(&self, func: impl FnOnce(&ActionStackFrame)) {
        self.current_state.borrow_mut().pop_with(func);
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
        unsafe { self.tracker.pop() };
    }
}
