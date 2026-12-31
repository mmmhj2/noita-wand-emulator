mod runner;

use clap::Parser;
use noita_rust_intepreter::cli::Cli;
use simple_logger::SimpleLogger;

fn main() {
    if let Err(error) = try_main() {
        eprintln!("Error: {error:#}");
        std::process::exit(1);
    }
}

fn try_main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    if let Err(error) = cli.validate_mode() {
        error.exit();
    }

    SimpleLogger::new()
        .with_level(cli.log_level.into())
        .init()
        .map_err(|error| anyhow::anyhow!("failed to initialize logging: {error}"))?;

    let report = runner::run(&cli)?;
    print!("{report}");
    Ok(())
}
