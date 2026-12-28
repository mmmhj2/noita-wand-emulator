//! Tracker for projectile and shot state

use std::cell::{Ref, RefCell};

use crate::utils::call_graph::{call_tree::CallTree, stack_frames::ProjectileStackFrame};

#[derive(Debug)]
pub struct ProjectileStackTracker {
    current_state: RefCell<CallTree<ProjectileStackFrame>>
}

impl ProjectileStackTracker {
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
        frame: ProjectileStackFrame
    ) -> ProjectileStackTrackerGuard<'_> {
        self.current_state.borrow_mut().push(frame);
        ProjectileStackTrackerGuard::new(self)
    }

    pub unsafe fn push_raw(&self, frame: ProjectileStackFrame) {
        self.current_state.borrow_mut().push(frame);
    }

    /// Pop the item from the action stack.
    /// 
    /// If current action is the root action, its call tree will be saved
    pub unsafe fn pop(&self) {
        self.current_state.borrow_mut().pop();
    }

    pub unsafe fn pop_with(&self, func: impl FnOnce(&ProjectileStackFrame)) {
        self.current_state.borrow_mut().pop_with(func);
    }

    pub fn get_call_tree(&self) -> Ref<'_, CallTree<ProjectileStackFrame>> {
        self.current_state.borrow()
    }
}

pub struct ProjectileStackTrackerGuard<'a> {
    tracker: &'a ProjectileStackTracker
}

impl <'a> ProjectileStackTrackerGuard<'a> {
    pub fn new(
        tracker: &'a ProjectileStackTracker
    ) -> Self {
        Self { tracker }
    }
}

impl <'a> Drop for ProjectileStackTrackerGuard<'a> {
    fn drop(&mut self) {
        unsafe { self.tracker.pop() };
    }
}
