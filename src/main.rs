use std::path::PathBuf;

use mlua::Table;

mod lua_vm;

const EVAL_SCRIPT : &str = r#"
state_from_game = {}
ConfigGunActionInfo_Init(state_from_game)
_add_card_to_deck("BURST_2", "iid_0", -1, true)
_add_card_to_deck("DIVIDE_10", "iid_1", -1, true)
_add_card_to_deck("DIVIDE_10", "iid_2", -1, true)
_add_card_to_deck("DIVIDE_4", "iid_3", -1, true)
_add_card_to_deck("DIVIDE_2", "iid_4", -1, true)
_add_card_to_deck("ADD_TRIGGER", "iid_5", -1, true)
_add_card_to_deck("DAMAGE", "iid_6", -1, true)
_add_card_to_deck("DAMAGE", "iid_7", -1, true)
_add_card_to_deck("BLOOD_MAGIC", "iid_8", -1, true)
_add_card_to_deck("SLOW_BULLET", "iid_9", -1, true)
_start_shot(99999)
_draw_actions_for_shot(true)
"#;

fn main() {
    simple_logger::SimpleLogger::new().init().unwrap();

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap().get_vm();

    vm.load(EVAL_SCRIPT).exec().unwrap();
}
