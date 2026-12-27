//! Tests for trigger-like spells

use std::path::PathBuf;

use noita_rust_intepreter::lua_vm;

mod common;

#[test]
fn simple_trigger () {
    const SPELLS: [&str; 2] = [
        "LIGHT_BULLET_TRIGGER",
        "LIGHT_BULLET"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}

#[test]
fn trigger_burst () {
    const SPELLS: [&'static str; 4] = [
        "LIGHT_BULLET_TRIGGER",
        "BURST_2",
        "SLOW_BULLET",
        "SLOW_BULLET"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}

#[test]
fn add_trigger() {
    const SPELLS: [&str; 3] = [
        "ADD_TRIGGER",
        "LIGHT_BULLET",
        "LIGHT_BULLET"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}
