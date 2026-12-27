//! Test for some premade wand builds on noita.wiki.gg

use std::path::PathBuf;
use noita_rust_intepreter::lua_vm;

mod common;

/// https://noita.wiki.gg/wiki/Add_Trigger#Combining_with_Divide_By
#[test]
fn add_trigger_failure() {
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

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}

/// https://noita.wiki.gg/wiki/Expert_Guide:_High_Damage_Wands#Spell_Duplication
#[test]
#[should_panic(expected = "EntityInflictDamage")]
fn spell_duplication() {
    const SPELLS: [&'static str; 11] = [
        "TAU",
        "BLOOD_TO_POWER",
        "HITFX_CRITICAL_WATER",
        "ALPHA",
        "DIVIDE_10",
        "DIVIDE_4",
        "DIVIDE_2",
        "DIVIDE_2",
        "DUPLICATE",
        "LIGHT_BULLET",
        "MATERIAL_WATER"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}

/// https://noita.wiki.gg/wiki/Expert_Guide:_High_Damage_Wands#Wand_Refresh
#[test]
#[should_panic(expected = "EntityInflictDamage")]
fn wand_refresh() {
    const SPELLS: [&'static str; 13] = [
        "TAU",
        "BLOOD_TO_POWER",
        "HITFX_CRITICAL_WATER",
        "ALPHA",
        "DIVIDE_10",
        "DIVIDE_4",
        "DIVIDE_2",
        "DIVIDE_2",
        "DUPLICATE",
        "LIGHT_BULLET",
        "BURST_3",
        "MATERIAL_WATER",
        "WAND_REFRESH"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();
}
