use std::path::PathBuf;

use mlua::Table;

mod lua_vm;

const EVAL_SCRIPT : &str = r#"
state_from_game = {}
ConfigGunActionInfo_Init(state_from_game)
_add_card_to_deck("BURST_2", 0, -1, true)
_add_card_to_deck("DIVIDE_10", 1, -1, true)
_add_card_to_deck("DIVIDE_10", 2, -1, true)
_add_card_to_deck("DIVIDE_4", 3, -1, true)
_add_card_to_deck("DIVIDE_2", 4, -1, true)
_add_card_to_deck("ADD_TRIGGER", 5, -1, true)
_add_card_to_deck("DAMAGE", 6, -1, true)
_add_card_to_deck("DAMAGE", 7, -1, true)
_add_card_to_deck("BLOOD_MAGIC", 8, -1, true)
_add_card_to_deck("SLOW_BULLET", 9, -1, true)
_start_shot(99999)
_draw_actions_for_shot(true)
"#;

fn main() {
    simple_logger::SimpleLogger::new().init().unwrap();

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap().get_vm();

    vm.load(EVAL_SCRIPT).exec().unwrap();
}
