use std::path::PathBuf;

use mlua::Table;

use crate::driver::{Driver, Spell};

mod lua_vm;
mod driver;

const EVAL_SCRIPT : &str = r#"_start_shot(99999)
_draw_actions_for_shot(true)
"#;

const SPELLS: [&'static str; 10] = [
    "BURST_2",
    "DIVIDE_10",
    "DIVIDE_10",
    "DIVIDE_4",
    "DIVIDE_2",
    "ADD_TRIGGER",
    "DAMAGE",
    "DAMAGE",
    "BLOOD_MAGIC",
    "SLOW_BULLET"
];

fn main() {
    simple_logger::SimpleLogger::new().init().unwrap();

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap().get_vm();

    let driver = Driver::new();
    let spells: Vec<Spell> = SPELLS.iter()
        .map(|name| Spell::new(std::borrow::Cow::Borrowed(name)))
        .collect();
    driver.with_spells(spells.into_iter())
        .build_chunk(&vm)
        .exec()
        .unwrap();

    vm.load(EVAL_SCRIPT).exec().unwrap();

    let mana = vm.globals().get::<f64>("mana")
        .expect("mana should present");
    log::info!("mana cost: {}", 99999.0-mana);
}
