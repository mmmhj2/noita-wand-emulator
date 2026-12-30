use std::path::PathBuf;

use crate::utils::call_graph::stack_frames::ProjectileStackFrame::ProjectileSpawn;
use crate::{solver::nominal_damage::NominalDamage, utils::call_graph::stack_frames::ProjectileSpawnStackFrame};

use crate::{driver::{Driver, Spell}, solver::environ::Solver, utils::call_graph::stack_frames::{ActionStackFrame, ProjectileStackFrame}, solver::projectile_lib::ProjectileLibrary};

mod lua_vm;
mod driver;
mod utils;
mod solver;

const EVAL_SCRIPT : &str = r#"_start_shot(99999)
_draw_actions_for_shot(true)
_start_shot(99999)
_draw_actions_for_shot(true)
"#;

const SPELLS: [&'static str; 9] = [
    "LIGHT_BULLET_TRIGGER",
    "BURST_2",
    "SLOW_BULLET",
    "SLOW_BULLET",
    "ADD_TRIGGER",
    "LIGHT_BULLET",
    "BURST_2",
    "SLOW_BULLET",
    "SLOW_BULLET"
];

fn main() {
    simple_logger::SimpleLogger::new().with_level(log::LevelFilter::Info).init().unwrap();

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

    let tracker = vm.get_tracker();

    tracker.get_action_stack_tracker()
        .get_call_tree()
        .depth_first_traversal(
        |item: &ActionStackFrame, depth: usize| {
                println!(
                    "{}{:?}",
                    "\t".repeat(depth),
                    item
                )
            }
        );

    tracker.get_projectile_stack_tracker()
        .get_call_tree()
        .depth_first_traversal(
            |item: &ProjectileStackFrame, depth: usize| {
                println!(
                    "{}{:?}",
                    "\t".repeat(depth),
                    item
                )
            }
        );

    let projectile_lib = ProjectileLibrary::parse(&PathBuf::from("./resources/")).unwrap();
    let solver = Solver::from_call_tree(
        &projectile_lib,
        &tracker.get_projectile_stack_tracker().get_call_tree(),
        0
    );


    if let ProjectileSpawn(projectile) 
        = tracker.get_projectile_stack_tracker()
            .get_call_tree()
            .data(1) {
        let nominal = NominalDamage::solve(&solver, &projectile.file);
        println!("Nominal damage: {:?}", nominal);
    } else {
        panic!()
    }
}
