//! Tracker for action call stacks

use std::{cell::RefCell, collections::VecDeque, fmt::format, rc::Rc};

use crate::lua_vm::table::utils::NilToString;

#[derive(Debug)]
pub struct ActionStackFrame {
    pub id: String,
    pub iid: Option<String>,
    pub recursion_level: Option<i64>,
    pub iteration: Option<i64>
}

#[derive(Debug)]
pub struct ActionStackState {
    stack: VecDeque<ActionStackFrame>
}

impl ActionStackState {
    pub fn new() -> Self {
        Self { stack: VecDeque::new() }
    }

    pub fn push(
        &mut self,
        id: &str,
        iid: Option<&str>,
        recursion_level: Option<i64>,
        iteration: Option<i64>
    ) {
        self.stack.push_back(ActionStackFrame {
            id: id.to_string(),
            iid: iid.map(|x| x.to_string()),
            recursion_level,
            iteration
        });
    }

    pub fn pop(&mut self) -> Option<ActionStackFrame> {
        self.stack.pop_back()
    }

    pub fn iter(&self) -> std::collections::vec_deque::Iter<ActionStackFrame> {
        self.into_iter()
    }
}

impl <'a> IntoIterator for &'a ActionStackState {
    type Item = &'a ActionStackFrame;
    type IntoIter = std::collections::vec_deque::Iter<'a, ActionStackFrame>;

    fn into_iter(self) -> Self::IntoIter { self.stack.iter() }
}

impl IntoIterator for ActionStackState {
    type Item = ActionStackFrame;
    type IntoIter = std::collections::vec_deque::IntoIter<ActionStackFrame>;

    fn into_iter(self) -> Self::IntoIter { self.stack.into_iter() }
}

#[derive(Debug)]
pub struct ActionStackTracker {
    current_state: RefCell<ActionStackState>,
}

impl ActionStackTracker {
    pub fn new() -> Self {
        Self {
            current_state: ActionStackState::new().into()
        }
    }

    pub fn push(
        &self,
        id: &str,
        iid: Option<&str>,
        recursion_level: Option<i64>,
        iteration: Option<i64>
    ) {
        let call_stack: String = self.current_state.borrow()
            .iter()
            .map(|f| format!("\t({}, {})", f.id, f.iid.clone().unwrap_to_string()))
            .collect();

        log::info!("Call stack:\n{}", call_stack);
        self.current_state.borrow_mut().push(id, iid, recursion_level, iteration);
    }

    pub fn pop(&self) {
        self.current_state.borrow_mut().pop();
    }
}
