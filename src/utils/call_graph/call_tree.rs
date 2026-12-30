//! Support library for call graphs
//! 
//! TODO: maybe try `petgraph`

use std::{collections::VecDeque, fmt::Debug, ops::{Index, IndexMut}};


pub type NodeId = usize;

#[derive(Debug)]
struct CallTreeNode <T> {
    pub data: T,
    pub callee: Vec<NodeId>
}

impl<T> CallTreeNode<T> {
    pub fn new(node: T) -> Self {
        Self { data: node, callee: Vec::new() }
    }
}

#[derive(Debug)]
pub struct CallTree <T> {
    arena: Vec<CallTreeNode<T>>,
    current_stack: VecDeque<NodeId>,
    roots: Vec<NodeId>
}

impl<T> CallTree<T> {
    pub fn new() -> Self {
        Self {
            arena: Vec::new(),
            current_stack: VecDeque::new(),
            roots: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        if !self.current_stack.is_empty() {
            log::warn!("Call tree cleared with an active stack. `pop()` may panic.");
        }
        self.arena.clear();
        self.current_stack.clear();
        self.roots.clear();
    }

    pub fn push(&mut self, node: T) {
        let current_idx = self.arena.len();
        self.arena.push(CallTreeNode::new(node));

        if let Some(stack_top) = self.current_stack.back() {
            self.arena.index_mut(*stack_top).callee.push(current_idx);
        }

        self.current_stack.push_back(current_idx);
    }

    /// Pop the stack frame from current call stack.
    /// 
    /// If current call stack is empty, this stack frame is considered as a root
    /// function and recorded.
    pub fn pop(&mut self) -> &T {
        let id = self.current_stack.pop_back()
            .expect("call stack underflow");

        if self.current_stack.is_empty() {
            self.roots.push(id);
        }

        &self.arena.index(id).data
    }

    pub fn pop_with(&mut self, func: impl FnOnce(&T) -> ()) -> &T {
        let id = self.current_stack.pop_back()
            .expect("call stack underflow");
        func(&self.arena.index(id).data);

        if self.current_stack.is_empty() {
            self.roots.push(id);
        }

        &self.arena.index(id).data
    }

    /// Pop the stack frame from current call stack, and modify the stack frame.
    /// 
    /// If current call stack is empty, this stack frame is considered as a root
    /// function and recorded.
    /// 
    /// Can be used if you want to record something when the called function
    /// exits.
    pub fn pop_and_modify(&mut self, func: impl FnOnce(&mut T) -> ()) -> &T {
        let id = self.current_stack.pop_back()
            .expect("call stack underflow");
        func(&mut self.arena.index_mut(id).data);

        if self.current_stack.is_empty() {
            self.roots.push(id);
        }

        &self.arena.index(id).data
    }

    /// Index the current call tree for data.
    /// 
    /// Panics
    /// ---
    /// Panicks if index is out of range.
    pub fn data(&self, id: NodeId) -> &T {
        &self.arena.index(id).data
    }

    /// Index the current call tree for callee.
    /// 
    /// Panics
    /// ---
    /// Panicks if index is out of range.
    pub fn callee(&self, id: NodeId) -> &[NodeId] {
        &self.arena.index(id).callee
    }

    /// Get root indices of the tree.
    pub fn roots(&self) -> &[NodeId] {
        &self.roots
    }

    fn depth_first_traversal_internal(
        &self,
        func: &impl Fn(&T, usize) -> (),
        index: NodeId,
        depth: usize,
    ) {
        let node = self.arena.index(index);
        func(&node.data, depth);
        for callee in &node.callee {
            self.depth_first_traversal_internal(func, *callee, depth + 1);
        }
    }

    fn depth_first_traversal_mut_internal(
        &self,
        func: &mut impl FnMut(&T, usize) -> (),
        index: NodeId,
        depth: usize,
    ) {
        let node = self.arena.index(index);
        func(&node.data, depth);
        for callee in &node.callee {
            self.depth_first_traversal_mut_internal(func, *callee, depth + 1);
        }
    }

    /// Perform a Depth-First Traversal on the saved call forest.
    /// 
    /// Call trees are saved after all its callees are resolved by
    /// [`Self::pop()`] or [`Self::pop_and_modify()`].
    /// 
    /// Parameters
    /// ---
    /// - `func`: the function called when an action call is first visited
    ///   (i.e. preorder). Takes the current frame and recursion depth as
    ///   arguments.
    pub fn depth_first_traversal(&self, func: impl Fn(&T, usize) -> ()) {
        for root in &self.roots {
            self.depth_first_traversal_internal(&func, *root, 0);
        }
    }

    pub fn depth_first_traversal_mut(&self, mut func: impl FnMut(&T, usize) -> ()) {
        for root in &self.roots {
            self.depth_first_traversal_mut_internal(&mut func, *root, 0);
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use std::fmt::Display;

    fn print_tree<T>(node: &T, depth: usize)
    where
        T: Display,
    {
        println!("{}{}", "\t".repeat(depth), node);
    }

    fn print_tree_to_string<T>(strings: &mut Vec<String>, node: &T, depth: usize)
    where
        T: Display,
    {
        strings.push(format!("{}{}", "-".repeat(depth), node));
    }

    #[test]
    fn call_tree_test() {
        let mut call_tree: CallTree<u32> = CallTree::new();

        call_tree.push(1);
            call_tree.push(2);
            call_tree.pop();
            call_tree.push(3);
                call_tree.push(4);
                call_tree.pop();
            call_tree.pop();
        call_tree.pop();

        call_tree.depth_first_traversal(print_tree);

        let mut strings = Vec::new();
        call_tree.depth_first_traversal_mut(|n, d| print_tree_to_string(&mut strings, n, d));
        assert_eq!(strings, vec!["1", "-2", "-3", "--4"]);
    }
}
