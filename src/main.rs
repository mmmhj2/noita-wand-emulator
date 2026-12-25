use std::path::PathBuf;

mod lua_vm;

fn main() {
    simple_logger::SimpleLogger::new().init().unwrap();

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
}
