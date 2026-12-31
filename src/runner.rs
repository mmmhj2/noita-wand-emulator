//! Binary-private orchestration for running one emulated shot and rendering its report.

use std::borrow::Cow;
use std::fmt::Debug;

use noita_rust_intepreter::cli::Cli;
use noita_rust_intepreter::driver::damage_report::{
    DamageCallTree, DamageReport, DamageReportNode,
};
use noita_rust_intepreter::driver::orchestrator::Orchestrator;
use noita_rust_intepreter::lua_vm::{EcsEmulationConfig, PatcherConfig};
use noita_rust_intepreter::utils::call_graph::call_tree::CallTree;

/// Run one wand shot and return the complete stdout report.
pub fn run(cli: &Cli) -> anyhow::Result<String> {
    let ecs_config = EcsEmulationConfig {
        initial_hp: cli.initial_hp,
        initial_money: cli.initial_money,
    };
    let patcher_config = PatcherConfig { ecs: ecs_config };
    let mut orchestrator = Orchestrator::try_new(&cli.resources, &patcher_config)?;

    let spells = cli.actions.iter().map(|s| Cow::Owned(s.clone()));
    let wand = orchestrator.set_wand(spells)?;
    let eval = wand.evaluate(cli.mana)?;

    let tracker = eval.get_tracker();
    let action_tree = tracker.get_action_stack_tracker().get_call_tree();
    let projectile_tree = tracker.get_projectile_stack_tracker().get_call_tree();
    let projectile_spawn_count = eval.count_projectile_spawns();

    let mut report = String::new();
    report.push_str(&format!("Starting mana: {}\n", format_number(cli.mana)));
    report.push_str(&format!(
        "Mana cost: {}\n",
        format_number(eval.get_mana_cost())
    ));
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
        report.push_str("\nDamage (all recorded projectile-state groups):\n");
        let damage = eval.generate_damage_report()?;
        report.push_str(&render_damage(&damage));
    }

    Ok(report)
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

fn render_damage(report: &DamageReport) -> String {
    let tree = report.tree();
    if tree.roots().is_empty() {
        return "(no projectile groups recorded)\n".to_string();
    }

    let mut lines = Vec::new();
    for root in tree.roots() {
        render_damage_node(tree, *root, 0, &mut lines);
    }
    lines.join("\n") + "\n"
}

fn render_damage_node(tree: &DamageCallTree, node: usize, depth: usize, lines: &mut Vec<String>) {
    let tabs = "\t".repeat(depth);
    match tree.data(node) {
        DamageReportNode::ProjectileGroup(group) => {
            lines.push(format!("{tabs}{group:?}"));
            if tree.callee(node).is_empty() {
                lines.push(format!("{tabs}\t(no projectile spawns)"));
            }
        }
        DamageReportNode::Damage(damage) => {
            lines.push(format!("{tabs}{}:", damage.projectile()));
            let fields = "\t".repeat(depth + 1);
            lines.push(format!(
                "{fields}NominalDamage: {:?}",
                damage.nominal_damage()
            ));
            lines.push(format!(
                "{fields}CriticalDamage: {:?}",
                damage.critical_damage()
            ));
            lines.push(format!(
                "{fields}MaximalVelocityDamage: {:?}",
                damage.maximal_velocity_damage()
            ));
        }
    }

    for callee in tree.callee(node) {
        render_damage_node(tree, *callee, depth + 1, lines);
    }
}

fn format_number(value: f64) -> String {
    if value == 0.0 {
        "0".to_string()
    } else {
        value.to_string()
    }
}
