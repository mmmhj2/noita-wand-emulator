//! Tests for trigger-like spells

use std::path::PathBuf;

use noita_rust_intepreter::lua_vm;

mod common;

#[test]
fn simple_trigger() {
    const SPELLS: [&str; 2] = ["LIGHT_BULLET_TRIGGER", "LIGHT_BULLET"];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(&path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}

#[test]
fn trigger_burst() {
    const SPELLS: [&'static str; 4] = [
        "LIGHT_BULLET_TRIGGER",
        "BURST_2",
        "SLOW_BULLET",
        "SLOW_BULLET",
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(&path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}

#[test]
fn add_trigger() {
    const SPELLS: [&str; 3] = ["ADD_TRIGGER", "LIGHT_BULLET", "SLOW_BULLET"];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(&path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();

    let mut found_add_trigger = false;
    let mut found_light_bullet = false;
    vm.get_tracker()
        .get_action_stack_tracker()
        .get_call_tree()
        .depth_first_traversal_mut(|action, _depth| {
            if action.id == "ADD_TRIGGER" {
                found_add_trigger = true;
            }
            if action.id == "LIGHT_BULLET" {
                found_light_bullet = true;
            }
        });

    // ADD_TRIGGER calls `add_projectile_x` directly, and skips the action function of LIGHT_BULLET.
    assert!(
        found_add_trigger,
        "the action tree should be populated so the negative check is meaningful"
    );
    assert!(!found_light_bullet);
}
