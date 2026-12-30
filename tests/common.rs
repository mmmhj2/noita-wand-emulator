use std::path::PathBuf;

use noita_rust_intepreter::{driver::{Driver, Spell}, lua_vm::LuaVM, solver::projectile_lib::ProjectileLibrary, utils::call_graph::stack_frames::ActionStackFrame};

const EVAL_SCRIPT : &str = r#"_start_shot(99999)
_draw_actions_for_shot(true)
"#;

pub fn print_action_call_tree(vm: &LuaVM) {
    vm.get_tracker().get_action_stack_tracker().get_call_tree().depth_first_traversal(
        |item , depth: usize| {
            println!(
                "{}{:?}",
                "\t".repeat(depth),
                item
            )
        }
    );
}

pub fn print_projectile_call_tree(vm: &LuaVM) {
    vm.get_tracker().get_projectile_stack_tracker().get_call_tree().depth_first_traversal(
        |item , depth: usize| {
            println!(
                "{}{:?}",
                "\t".repeat(depth),
                item
            )
        }
    );
}

pub fn execute_spells(spells: &[&'static str], vm: &LuaVM) -> mlua::Result<()> {
    let lua = vm.get_vm();

    let driver = Driver::new();
    let spells: Vec<Spell> = spells.iter()
        .map(|name| Spell::new(std::borrow::Cow::Borrowed(name)))
        .collect();
    driver.with_spells(spells.into_iter())
        .build_chunk(&lua)
        .exec()?;
    lua.load(EVAL_SCRIPT).exec()?;

    Ok(())
}

pub fn load_projectile_library() -> ProjectileLibrary {
    let path = PathBuf::from("./resources/");
    ProjectileLibrary::parse(&path).unwrap()
}

/// Calculate relative value of two floating point values.
/// 
/// Assumes `value` ~= `true_value`, or suffers from catastrophic cancellation.
/// 
/// TODO: maybe use `num` or `num_traits` for generic?
pub fn relative_error(value: f64, true_value: f64) -> f64
{
    (value - true_value) / value
}
