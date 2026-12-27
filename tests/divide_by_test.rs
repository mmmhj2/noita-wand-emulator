//! tests for divide-by chains

use std::path::PathBuf;
use noita_rust_intepreter::lua_vm;

mod common;

#[test]
fn divide_by_chain_4_10_2() {
    const SPELLS: [&str; 4] = [
        "DIVIDE_4",
        "DIVIDE_10",
        "DIVIDE_2",
        "LIGHT_BULLET"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}

#[test]
fn divide_by_chain_10_10_10() {
    const SPELLS: [&str; 4] = [
        "DIVIDE_10",
        "DIVIDE_10",
        "DIVIDE_10",
        "LIGHT_BULLET"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}

#[test]
fn divide_by_chain_10_10_4_2() {
    const SPELLS: [&str; 5] = [
        "DIVIDE_10",
        "DIVIDE_10",
        "DIVIDE_4",
        "DIVIDE_2",
        "LIGHT_BULLET"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}

#[test]
fn divide_by_modifier_naive() {
    const SPELLS: [&str; 3] = [
        "DIVIDE_10",
        "DAMAGE",
        "LIGHT_BULLET"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}

#[test]
fn divide_by_modifier_correct() {
    const SPELLS: [&str; 6] = [
        "DIVIDE_10",
        "DIVIDE_10",
        "DIVIDE_4",
        "DIVIDE_2",
        "DAMAGE",
        "LIGHT_BULLET"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}
