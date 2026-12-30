//! High damage wand builds to test the damage solver
//! 
//! Most are from https://noita.wiki.gg/wiki/Expert_Guide:_High_Damage_Wands

use std::path::PathBuf;
use noita_rust_intepreter::{lua_vm, solver::{critical_damage::CriticalDamage, damages::DamageTypes, environ::Solver, nominal_damage::NominalDamage, velocity_dependent_damage::MaximalVelocityDamage::{self, Conditional, Unconditional}}, utils::call_graph::stack_frames::{ProjectileSpawnStackFrame, ProjectileStackFrame::ProjectileSpawn}};
mod common;

#[test]
fn high_damage_wands_crit() {
    const SPELLS: [&'static str; 19] = [
        "BURST_4",
        "MATERIAL_BLOOD",
        "DIVIDE_2",
        "DIVIDE_10",
        "LIGHT_BULLET",
        "DIVIDE_10",
        "DIVIDE_10",
        "DIVIDE_4",
        "DIVIDE_2",
        "ADD_TRIGGER",
        "HITFX_CRITICAL_BLOOD",
        "HITFX_CRITICAL_BLOOD",
        "HITFX_CRITICAL_BLOOD",
        "DIVIDE_10",
        "DIVIDE_10",
        "DIVIDE_4",
        "DIVIDE_2",
        "DIVIDE_2",
        "BLOOD_TO_POWER"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();

    let projectiles = vm.get_tracker()
        .get_projectile_stack_tracker();
    let projectile_lib = common::load_projectile_library();
    let solver = Solver::from_call_tree(
        &projectile_lib,
        &projectiles.get_call_tree(),
        0
    );

    let mut total_projectile_damage = 0.0;
    for proj_id in projectiles.get_call_tree().callee(0) {
        if let ProjectileSpawn(stack_frame) = &projectiles.get_call_tree().data(*proj_id) {
            let nominal = NominalDamage::solve(&solver, &stack_frame.file);
            let critical = CriticalDamage::solve(&solver, &nominal);
            println!("{}: \n\t{:?}\n\t{:?}", &stack_frame.file, nominal, critical);
            total_projectile_damage += critical.damage_with_stain
                .as_ref()
                .unwrap()
                .get(&DamageTypes::Projectile)
                .cloned()
                .unwrap_or(0.0);
        }
    }
    total_projectile_damage *= 25.0;
    println!("Total projectile damage: {:e}", total_projectile_damage);
    assert!(common::relative_error(total_projectile_damage, 4.61e12) <= 0.1)
}

#[test]
fn high_damage_wands_velocity() {
    simple_logger::SimpleLogger::new().with_level(log::LevelFilter::Info).init().unwrap();

    const SPELLS: [&'static str; 23] = [
        "GRAVITY_ANTI",
        "PIERCING_SHOT",
        "BURST_4",
        "MATERIAL_WATER",
        "DIVIDE_4",
        "DIVIDE_10",
        "RUBBER_BALL",
        "DIVIDE_10",
        "DIVIDE_10",
        "DIVIDE_4",
        "DIVIDE_2",
        "ADD_TRIGGER",
        "ACCELERATING_SHOT",
        "HOMING_ROTATE",
        "HITFX_CRITICAL_WATER",
        "HITFX_CRITICAL_WATER",
        "HITFX_CRITICAL_WATER",
        "DIVIDE_10",
        "DIVIDE_10",
        "DIVIDE_4",
        "DIVIDE_2",
        "DIVIDE_2",
        "BLOOD_TO_POWER"
    ];

    let path: PathBuf = [r".", "resources"].iter().collect();
    let vm = lua_vm::LuaVM::try_new(path).unwrap();
    common::execute_spells(&SPELLS, &vm).unwrap();

    common::print_action_call_tree(&vm);
    common::print_projectile_call_tree(&vm);

    let projectiles = vm.get_tracker()
        .get_projectile_stack_tracker();
    let projectile_lib = common::load_projectile_library();
    let solver = Solver::from_call_tree(
        &projectile_lib,
        &projectiles.get_call_tree(),
        0
    );

    let mut total_projectile_damage = 0.0;
    for proj_id in projectiles.get_call_tree().callee(0) {
        if let ProjectileSpawn(stack_frame) = &projectiles.get_call_tree().data(*proj_id) {
            let nominal = NominalDamage::solve(&solver, &stack_frame.file);
            let critical = CriticalDamage::solve(&solver, &nominal);
            let velocity = MaximalVelocityDamage::solve(&solver, &stack_frame.file, &critical);

            println!("{}: \n\t{:?}\n\t{:?}\n\t{:?}", &stack_frame.file, nominal, critical, velocity);
            total_projectile_damage += if let Unconditional(mult) = velocity {
                mult
            } else if let Conditional(mult) = velocity {
                mult
            } else {
                critical.damage_with_stain
                    .as_ref()
                    .unwrap()
                    .get(&DamageTypes::Projectile)
                    .cloned()
                    .unwrap_or(0.0)
            };
        }
    }
    total_projectile_damage *= 25.0;
    println!("Total projectile damage: {:e}", total_projectile_damage);
}
