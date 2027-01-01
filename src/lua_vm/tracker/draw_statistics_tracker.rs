//! Tracker for action draw statistics.

use std::cell::RefCell;

#[derive(Debug, Clone, Default)]
struct DrawStatisticsTrackerInner {
    /// Total count of `draw_actions` calls.
    pub attempted_draw: usize,
    /// `draw_actions` failed due to `dont_draw_actions` set to true.
    pub failed_draw: usize,

    /// Total count of actions accumulated by `draw_actions` calls.
    pub attempted_draw_actions: usize,
    /// Actions failed to be drawn.
    pub failed_draw_actions: usize,

    pub attempted_recursion_checks: usize,
    pub failed_recursion_checks: usize
}

#[derive(Debug)]
pub struct DrawStatisticsTracker {
    inner: RefCell<DrawStatisticsTrackerInner>
}

impl DrawStatisticsTracker {
    pub fn new() -> Self {
        Self { inner: DrawStatisticsTrackerInner::default().into() }
    }

    pub fn draw_succeeded(&self, action_count: usize) {
        let mut inner = self.inner.borrow_mut();
        inner.attempted_draw += 1;
        inner.attempted_draw_actions += action_count
    }

    pub fn draw_failed(&self, action_count: usize) {
        let mut inner = self.inner.borrow_mut();
        inner.attempted_draw += 1;
        inner.failed_draw += 1;

        inner.attempted_draw_actions += action_count;
        inner.failed_draw_actions += action_count;
    }

    pub fn reccheck(&self, failed: bool) {
        let mut inner = self.inner.borrow_mut();
        inner.attempted_recursion_checks += 1;
        if failed {
            inner.failed_recursion_checks += 1;
        }
    }

    pub fn reset(&self) {
        let mut inner = self.inner.borrow_mut();
        *inner = DrawStatisticsTrackerInner::default();
    }

    /// Get attempted draw_actions calls.
    /// 
    /// The tuple consisted of two elements:
    /// 1. number of calls to the `draw_actions` function.
    /// 2. total number of actions that would be drawn.
    pub fn get_attempted_draws(&self) -> (usize, usize) {
        let inner = self.inner.borrow();
        (inner.attempted_draw, inner.attempted_draw_actions)
    }

    pub fn get_failed_draws(&self) -> (usize, usize) {
        let inner = self.inner.borrow();
        (inner.failed_draw, inner.failed_draw_actions)
    }

    pub fn get_attempted_reccheck(&self) -> usize {
        self.inner.borrow().attempted_recursion_checks
    }

    pub fn get_failed_reccheck(&self) -> usize {
        self.inner.borrow().failed_recursion_checks
    }
}
