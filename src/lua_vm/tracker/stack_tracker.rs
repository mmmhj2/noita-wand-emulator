
use std::cell::{Ref, RefCell};
use crate::utils::call_graph::{call_tree::CallTree, stack_frames::{ActionStackFrame, ProjectileStackFrame}};

#[derive(Debug)]
pub struct StackTracker<T> {
    current_state: RefCell<CallTree<T>>
}

impl <T> StackTracker<T> {

    pub fn new() -> Self {
        Self {
            current_state: CallTree::new().into()
        }
    }

    /// Push a stack frame into the action tracker.
    /// 
    /// Returns a RAII guard that pops the stack when dropped.
    #[must_use]
    pub fn push(&'_ self, frame: T) -> StackTrackerGuard<'_, T> {
        self.current_state.borrow_mut().push(frame);
        StackTrackerGuard::new(self)
    }

    /// Push a stack frame without creating the RAII guard.
    /// 
    /// Safety
    /// ---
    /// Pushing a frame itself does not incur any unsafe behavior, but without
    /// the RAII guard the popping may not be called correctly, leading to
    /// memory leak. It is therefore marked as unsafe as a reminder.
    pub unsafe fn push_raw(&self, frame: T) {
        self.current_state.borrow_mut().push(frame);
    }

    /// Pop the item from the action stack.
    /// 
    /// If current action is the root action, its call tree will be saved.
    pub fn pop(&self) {
        self.current_state.borrow_mut().pop();
    }

    /// Pop the item from the stack and invoke a callback with the popped item.
    pub fn pop_with(&self, func: impl FnOnce(&T)) {
        self.current_state.borrow_mut().pop_with(func);
    }

    pub fn get_call_tree(&self) -> Ref<'_, CallTree<T>> {
        self.current_state.borrow()
    }

    /// Discard all recorded calls and unfinished frames.
    /// 
    /// TODO: safeguard against orphan stack tracker guard.
    pub fn reset(&self) {
        *self.current_state.borrow_mut() = CallTree::new();
    }
}

pub struct StackTrackerGuard<'a, T> {
    tracker: &'a StackTracker<T>
}

impl <'a, T> StackTrackerGuard<'a, T> {
    pub fn new(
        tracker: &'a StackTracker<T>
    ) -> Self {
        Self { tracker }
    }
}

impl <'a, T> Drop for StackTrackerGuard<'a, T> {
    fn drop(&mut self) {
        self.tracker.pop();
    }
}

/// Tracker for action call stacks
pub type ProjectileStackTracker = StackTracker<ProjectileStackFrame>;

/// Tracker for projectiles and shot states
pub type ActionStackTracker = StackTracker<ActionStackFrame>;
