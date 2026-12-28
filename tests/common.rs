use noita_rust_intepreter::{driver::{Driver, Spell}, lua_vm::{LuaVM, tracker::stack_frames::{ActionStackFrame, ProjectileStackFrame}}};

const EVAL_SCRIPT : &str = r#"_start_shot(99999)
_draw_actions_for_shot(true)
"#;

pub fn print_action_call_tree(vm: &LuaVM) {
    vm.get_tracker().get_action_stack_tracker().get_call_tree().depth_first_traversal(
        |item: &ActionStackFrame, depth: usize| {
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
