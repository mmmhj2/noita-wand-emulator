//! Tracker for action call stacks

use std::{cell::{Ref, RefCell}, collections::VecDeque, fmt::format, rc::{Rc, Weak}};

use crate::lua_vm::tracker::{call_graph::CallTree, stack_frames::StackFrame};

#[derive(Debug)]
pub struct StackTracker {
    current_state: RefCell<CallTree<StackFrame>>
}

impl StackTracker {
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
        frame: StackFrame
    ) -> StackTrackerGuard<'_> {
        self.current_state.borrow_mut().push(frame);
        StackTrackerGuard::new(self)
    }

    pub unsafe fn push_raw(&self, frame: StackFrame) {
        self.current_state.borrow_mut().push(frame);
    }

    /// Pop the item from the action stack.
    /// 
    /// If current action is the root action, its call tree will be saved
    pub unsafe fn pop(&self) {
        self.current_state.borrow_mut().pop();
    }

    pub unsafe fn pop_with(&self, func: impl FnOnce(&StackFrame)) {
        self.current_state.borrow_mut().pop_with(func);
    }

    pub fn get_call_tree(&self) -> Ref<'_, CallTree<StackFrame>> {
        self.current_state.borrow()
    }
}

pub struct StackTrackerGuard<'a> {
    tracker: &'a StackTracker
}

impl <'a> StackTrackerGuard<'a> {
    pub fn new(
        tracker: &'a StackTracker
    ) -> Self {
        Self { tracker }
    }
}

impl <'a> Drop for StackTrackerGuard<'a> {
    fn drop(&mut self) {
        unsafe { self.tracker.pop() };
    }
}
