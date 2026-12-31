//! Binary-private orchestration for running one emulated shot and rendering its report.

use std::borrow::Cow;
use std::fmt::Debug;

use noita_rust_intepreter::cli::{Cli, Mode};
use noita_rust_intepreter::driver::damage_report::{
    DamageCallTree, DamageReport, DamageReportNode,
};
use noita_rust_intepreter::driver::orchestrator::Orchestrator;
use noita_rust_intepreter::lua_vm::{EcsEmulationConfig, PatcherConfig};
use noita_rust_intepreter::utils::call_graph::call_tree::CallTree;

mod batch;
mod single;

/// Run the selected mode and return the normal single-shot report, if any.
pub fn run(cli: &Cli) -> anyhow::Result<String> {
    match cli.mode() {
        Mode::SingleShot => single::run_single_shot(cli),
        Mode::Batch => {
            batch::run(cli)?;
            Ok(String::new())
        }
    }
}
