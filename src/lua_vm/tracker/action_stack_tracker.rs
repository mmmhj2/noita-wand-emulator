//! Tracker for action call stacks

use std::{cell::{Ref, RefCell}, collections::VecDeque, fmt::format, rc::{Rc, Weak}};

#[derive(Debug)]
pub struct ActionStackFrame {
    pub id: String,
    pub recursion_level: Option<i64>,
    pub iteration: Option<i64>,
    // I'm getting tired of this mess. Maybe try `petgraph` and get Graphviz export for free.
    pub callee: Vec<Rc<RefCell<ActionStackFrame>>>
}

#[derive(Debug)]
struct ActionStackState {
    pub stack: VecDeque<Rc<RefCell<ActionStackFrame>>>,
    pub call_tree_roots: Vec<Rc<RefCell<ActionStackFrame>>>
}

impl ActionStackState {
    pub fn new() -> Self {
        Self {
            stack: VecDeque::new(),
            call_tree_roots: Vec::new()
        }
    }

    pub fn push(
        &mut self,
        id: &str,
        recursion_level: Option<i64>,
        iteration: Option<i64>
    ) {
        let caller = 
            if let Some(top) = self.stack.back() {
                Some(top.clone())
            } else {
                None
            };
        let frame = Rc::new(RefCell::new(ActionStackFrame {
            id: id.to_string(),
            recursion_level,
            iteration,
            callee: vec![]
        }));

        if let Some(top) = caller {
            top.borrow_mut().callee.push(frame.clone());
        }

        self.stack.push_back(frame);
    }

    pub fn pop(&mut self) {
        let popped = self.stack
            .pop_back()
            .expect("action call stack underflow");

        if self.stack.is_empty() {
            self.call_tree_roots.push(popped);
        }
    }
}


#[derive(Debug)]
pub struct ActionStackTracker {
    current_state: RefCell<ActionStackState>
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
        recursion_level: Option<i64>,
        iteration: Option<i64>
    ) {
        self.current_state.borrow_mut().push(id, recursion_level, iteration);
    }

    /// Pop the item from the action stack.
    /// 
    /// If current action is the root action, its call tree will be saved
    pub fn pop(&self) {
        self.current_state.borrow_mut().pop();
    }

    fn traverse_call_trees_internal(
        func: &impl Fn(&ActionStackFrame, usize) -> (),
        item: &Rc<RefCell<ActionStackFrame>>,
        depth: usize
    ) {
        func(&item.borrow(), depth);
        for callee in &item.borrow().callee {
            Self::traverse_call_trees_internal(func, &callee, depth + 1);
        }
    }

    /// Perform a Depth-First Traversal on the saved call forest.
    /// 
    /// Call trees are saved after all its callees are resolved by [`pop()`].
    /// 
    /// Parameters
    /// ---
    /// - `func`: the function called when an action call is first visited
    ///   (i.e. preorder). Takes the current frame and recursion depth as
    ///   arguments.
    pub fn traverse_call_trees(&self, func: impl Fn(&ActionStackFrame, usize) -> ()) {
        let roots = &self.current_state.borrow().call_tree_roots;
        for root in roots.iter() {
            Self::traverse_call_trees_internal(&func, root, 0);
        }
    }
}
