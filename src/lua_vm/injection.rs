//! Manages code that should be injected into the lua

use mlua::Table;
pub mod dofile;

pub trait Patcher {
    /// Apply patch to the Lua intepreter by mutating the global variable table.
    fn patch(&self, ctx: &Table) -> Result<(), anyhow::Error>;
}
