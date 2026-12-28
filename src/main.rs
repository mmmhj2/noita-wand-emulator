use std::path::PathBuf;

use mlua::Table;

use crate::driver::{Driver, Spell};
use crate::lua_vm::tracker::stack_frames::StackFrame;

mod lua_vm;
mod driver;

const EVAL_SCRIPT : &str = r#"_start_shot(99999)
_draw_actions_for_shot(true)
_start_shot(99999)
_draw_actions_for_shot(true)
"#;

const SPELLS: [&'static str; 8] = [
    "LIGHT_BULLET_TRIGGER",
    "BURST_2",
    "SLOW_BULLET",
    "SLOW_BULLET",
    "LIGHT_BULLET_TRIGGER",
    "BURST_2",
    "SLOW_BULLET",
    "SLOW_BULLET"
];

fn main() {
    simple_logger::SimpleLogger::new().init().unwrap();

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();

    let driver = Driver::new();
    let spells: Vec<Spell> = SPELLS.iter()
        .map(|name| Spell::new(std::borrow::Cow::Borrowed(name)))
        .collect();
    driver.with_spells(spells.into_iter())
        .build_chunk(&vm.get_vm())
        .exec()
        .unwrap();

    vm.get_vm().load(EVAL_SCRIPT).exec().unwrap();

    let mana = vm.get_vm().globals().get::<f64>("mana")
        .expect("mana should present");
    log::info!("mana cost: {}", 99999.0-mana);

    vm.get_tracker().get_action_stack_tracker().get_call_tree().depth_first_traversal(
        |item: &StackFrame, depth: usize| {
            println!(
                "{}{:?}",
                "\t".repeat(depth),
                item
            )
        }
    );
}
