//! Binary-private orchestration for running one emulated shot and rendering its report.

use std::borrow::Cow;
use std::collections::HashSet;
use std::fmt::Debug;
use std::path::Path;

use anyhow::{Context, anyhow, bail};
use noita_rust_intepreter::cli::Cli;
use noita_rust_intepreter::driver::wand_generator::{WandGenerator, Spell};
use noita_rust_intepreter::lua_vm::{EcsEmulationConfig, LuaVM, PatcherConfig};
use noita_rust_intepreter::solver::critical_damage::CriticalDamage;
use noita_rust_intepreter::solver::environ::Solver;
use noita_rust_intepreter::solver::nominal_damage::NominalDamage;
use noita_rust_intepreter::solver::projectile_lib::ProjectileLibrary;
use noita_rust_intepreter::solver::velocity_dependent_damage::MaximalVelocityDamage;
use noita_rust_intepreter::utils::call_graph::call_tree::CallTree;
use noita_rust_intepreter::utils::call_graph::stack_frames::{
    ProjectileStackFrame, ProjectileStateGroupStackFrame,
};

/// Run one wand shot and return the complete stdout report.
pub fn run(cli: &Cli) -> anyhow::Result<String> {
    validate_resource_root(&cli.resources)?;

    let ecs_config = EcsEmulationConfig {
        initial_hp: cli.initial_hp,
        initial_money: cli.initial_money,
    };
    let patcher_config = PatcherConfig { ecs: ecs_config };
    let vm = LuaVM::try_new_with_ecs_config(cli.resources.clone(), patcher_config).with_context(
        || {
            format!(
                "failed to initialize the Lua VM from resource root `{}`",
                cli.resources.display()
            )
        },
    )?;

    let spells = cli
        .actions
        .iter()
        .cloned()
        .map(|action_id| Spell::new(Cow::Owned(action_id)));
    let driver = WandGenerator::new().with_spells(spells);
    driver
        .validate_actions(vm.get_vm())
        .context("invalid deck")?;
    driver
        .build_chunk(vm.get_vm())
        .exec()
        .context("failed to build the deck in Lua")?;

    let shot_script = format!(
        "_start_shot({:?})\n_draw_actions_for_shot(true)\n",
        cli.mana
    );
    vm.get_vm()
        .load(shot_script)
        .exec()
        .context("failed to execute the shot")?;

    let remaining_mana = vm
        .get_vm()
        .globals()
        .get::<f64>("mana")
        .context("failed to read `mana` after executing the shot")?;
    let mana_cost = cli.mana - remaining_mana;

    let tracker = vm.get_tracker();
    let action_tree = tracker.get_action_stack_tracker().get_call_tree();
    let projectile_tree = tracker.get_projectile_stack_tracker().get_call_tree();
    let projectile_spawn_count = count_projectile_spawns(&projectile_tree);

    let mut report = String::new();
    report.push_str(&format!("Starting mana: {}\n", format_number(cli.mana)));
    report.push_str(&format!(
        "Remaining mana: {}\n",
        format_number(remaining_mana)
    ));
    report.push_str(&format!("Mana cost: {}\n", format_number(mana_cost)));
    report.push_str(&format!("Projectile spawns: {projectile_spawn_count}\n"));

    if cli.trace_actions {
        report.push_str("\nAction call tree:\n");
        report.push_str(&render_tree(&action_tree));
    }

    if cli.trace_projectiles {
        report.push_str("\nProjectile call tree:\n");
        report.push_str(&render_tree(&projectile_tree));
    }

    if cli.damage {
        report.push_str("\nDamage (direct projectile spawns in initial shot):\n");
        report.push_str(&render_damage(&cli.resources, &projectile_tree)?);
    }

    Ok(report)
}

fn validate_resource_root(resources: &Path) -> anyhow::Result<()> {
    let gun_script = resources
        .join("data")
        .join("scripts")
        .join("gun")
        .join("gun.lua");

    if !resources.is_dir() {
        bail!(
            "resource root `{}` does not exist or is not a directory. expected a resource root containing `data/`",
            resources.display()
        );
    }
    if !gun_script.is_file() {
        bail!(
            "required gun script `{}` was not found under resource root `{}`. the resource root must contain `data/`",
            gun_script.display(),
            resources.display()
        );
    }

    Ok(())
}

fn count_projectile_spawns(tree: &CallTree<ProjectileStackFrame>) -> usize {
    let mut count = 0;
    tree.depth_first_traversal_mut(|frame, _| {
        if matches!(frame, ProjectileStackFrame::ProjectileSpawn(_)) {
            count += 1;
        }
    });
    count
}

fn render_tree<T: Debug>(tree: &CallTree<T>) -> String {
    if tree.roots().is_empty() {
        return "(empty)\n".to_string();
    }

    let mut lines = Vec::new();
    tree.depth_first_traversal_mut(|node, depth| {
        lines.push(format!("{}{:?}", "\t".repeat(depth), node));
    });
    let mut rendered = lines.join("\n");
    rendered.push('\n');
    rendered
}

fn find_initial_group(tree: &CallTree<ProjectileStackFrame>) -> Option<usize> {
    tree.roots().iter().copied().find(|&root| {
        matches!(
            tree.data(root),
            ProjectileStackFrame::ProjectileStateGroup(ProjectileStateGroupStackFrame::Initial)
        )
    })
}

fn render_damage(
    resources: &Path,
    tree: &CallTree<ProjectileStackFrame>,
) -> anyhow::Result<String> {
    let initial_group = find_initial_group(tree)
        .ok_or_else(|| anyhow!("no initial projectile-state group was recorded for the shot"))?;

    let projectile_names: Vec<String> = tree
        .callee(initial_group)
        .iter()
        .filter_map(|node| match tree.data(*node) {
            ProjectileStackFrame::ProjectileSpawn(spawn) => Some(spawn.file.clone()),
            _ => None,
        })
        .collect();

    if projectile_names.is_empty() {
        return Ok("(no direct projectile spawns)\n".to_string());
    }

    let has_shot_state = tree
        .callee(initial_group)
        .iter()
        .any(|node| matches!(tree.data(*node), ProjectileStackFrame::ProjectileState(_)));
    if !has_shot_state {
        bail!("cannot solve damage: initial projectile-state group has no shot state");
    }

    let projectile_lib = ProjectileLibrary::parse(resources).with_context(|| {
        format!(
            "failed to load projectile definitions from resource root `{}`",
            resources.display()
        )
    })?;

    let mut seen_missing = HashSet::new();
    let missing: Vec<&str> = projectile_names
        .iter()
        .map(String::as_str)
        .filter(|name| {
            projectile_lib.query(Path::new(name)).is_none() && seen_missing.insert(*name)
        })
        .collect();
    if !missing.is_empty() {
        let list = missing
            .iter()
            .map(|name| format!("`{name}`"))
            .collect::<Vec<_>>()
            .join(", ");
        bail!(
            "missing required projectile definition(s) under resource root `{}`: {list}",
            resources.display()
        );
    }

    let solver = Solver::from_call_tree(&projectile_lib, tree, initial_group);
    let mut report = String::new();
    for name in &projectile_names {
        let nominal = NominalDamage::solve(&solver, name);
        let critical = CriticalDamage::solve(&solver, &nominal);
        let maximal = MaximalVelocityDamage::solve(&solver, name, &critical);
        report.push_str(&format!(
            "  {name}:\n    NominalDamage: {nominal:?}\n    CriticalDamage: {critical:?}\n    MaximalVelocityDamage: {maximal:?}\n"
        ));
    }

    Ok(report)
}

fn format_number(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else {
        value.to_string()
    }
}
