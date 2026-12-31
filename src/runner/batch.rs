//! File-backed batch execution for the CLI.

use std::{
    borrow::Cow,
    fs,
    io::{BufWriter, Write},
    path::Path,
};

use anyhow::{Context, bail};
use noita_rust_intepreter::{
    cli::Cli,
    driver::{wand_metrics::WandMetrics, orchestrator::Orchestrator},
    lua_vm::{EcsEmulationConfig, PatcherConfig},
};

/// Evaluate every wand line and write completed measurements to the output file.
pub fn run(cli: &Cli) -> anyhow::Result<()> {
    let input_path = cli
        .batch
        .as_deref()
        .context("`--batch` requires an input file")?;
    let output_path = cli
        .output
        .as_deref()
        .context("`--output` requires an output file")?;

    // Reading first means unreadable input never truncates an existing output.
    let input = fs::read_to_string(input_path).with_context(|| {
        format!(
            "failed to read batch input `{}` as UTF-8",
            input_path.display()
        )
    })?;
    let input = input.strip_prefix('\u{feff}').unwrap_or(&input);
    reject_same_file(input_path, output_path)?;

    let patcher_config = PatcherConfig {
        ecs: EcsEmulationConfig {
            max_hp: cli.max_hp,
            initial_hp: cli.initial_hp,
            initial_money: cli.initial_money,
        },
    };
    let mut orchestrator = Orchestrator::try_new(&cli.resources, &patcher_config)?;
    // A malformed projectile library is a resource setup failure, not a row failure.
    orchestrator.load_projectile_library()?;

    let output_file = fs::File::create(output_path)
        .with_context(|| format!("failed to create batch output `{}`", output_path.display()))?;
    let mut output = BufWriter::new(output_file);
    write_record(&mut output, &WandMetrics::csv_header(), output_path)?;

    for (line_index, line) in input.lines().enumerate() {
        let line_number = line_index + 1;
        let actions: Vec<_> = line.split_ascii_whitespace().collect();
        if actions.is_empty() {
            bail!("line {line_number}: expected at least one ACTION_ID");
        }

        let metrics = evaluate_wand(&mut orchestrator, &actions, cli.mana)
            .with_context(|| format!("line {line_number}"))?;
        write_record(&mut output, &metrics.csv_row(), output_path)?;
    }

    output
        .flush()
        .with_context(|| format!("failed to flush batch output `{}`", output_path.display()))?;
    Ok(())
}

fn evaluate_wand(
    orchestrator: &mut Orchestrator,
    actions: &[&str],
    mana: f64,
) -> anyhow::Result<WandMetrics> {
    let spells = actions
        .iter()
        .map(|action| Cow::Owned((*action).to_owned()));
    let wand = orchestrator.set_wand(spells)?;
    let evaluation = wand.evaluate(mana)?;
    WandMetrics::from_evaluation(&evaluation)
}

fn write_record(output: &mut BufWriter<fs::File>, record: &str, path: &Path) -> anyhow::Result<()> {
    let line = format!("{record}\n");
    output
        .write_all(line.as_bytes())
        .with_context(|| format!("failed to write batch output `{}`", path.display()))?;
    output
        .flush()
        .with_context(|| format!("failed to flush batch output `{}`", path.display()))?;
    Ok(())
}

fn reject_same_file(input_path: &Path, output_path: &Path) -> anyhow::Result<()> {
    if !output_path.exists() {
        return Ok(());
    }

    let input = fs::canonicalize(input_path)
        .with_context(|| format!("failed to resolve batch input `{}`", input_path.display()))?;
    let output = fs::canonicalize(output_path)
        .with_context(|| format!("failed to resolve batch output `{}`", output_path.display()))?;
    if input == output {
        bail!(
            "batch input `{}` and output `{}` refer to the same file",
            input_path.display(),
            output_path.display()
        );
    }
    Ok(())
}
