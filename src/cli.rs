//! Command-line interface for the wand emulator.

use std::path::PathBuf;

use clap::{Parser, ValueEnum};

/// Emulate one Noita wand shot and optionally trace actions, projectiles, and damage.
#[derive(Debug, Parser)]
#[command(
    name = "noita-rust-intepreter",
    version,
    about,
    after_help = "Example:\n  noita-rust-intepreter --trace-actions --trace-projectiles --damage DIVIDE_4 DIVIDE_10 DIVIDE_2 LIGHT_BULLET"
)]
pub struct Cli {
    /// Resource root containing `data/`
    #[arg(short, long, value_name = "DIR", default_value = "resources")]
    pub resources: PathBuf,

    /// Starting mana for one shot
    #[arg(
        short,
        long,
        value_name = "NUMBER",
        default_value = "99999",
        allow_hyphen_values = true,
        value_parser = parse_non_negative_finite_f64
    )]
    pub mana: f64,

    /// Initial emulated player HP
    #[arg(
        long,
        value_name = "NUMBER",
        default_value = "1000000000",
        allow_hyphen_values = true,
        value_parser = parse_non_negative_finite_f64
    )]
    pub initial_hp: f64,

    /// Initial emulated wallet money
    #[arg(
        long,
        value_name = "NUMBER",
        default_value = "1000000000",
        allow_hyphen_values = true,
        value_parser = parse_non_negative_finite_f64
    )]
    pub initial_money: f64,

    /// Print the full action call tree
    #[arg(long)]
    pub trace_actions: bool,

    /// Print the full projectile/state call tree
    #[arg(long)]
    pub trace_projectiles: bool,

    /// Print nominal, critical, and maximum velocity-dependent damage
    #[arg(long)]
    pub damage: bool,

    /// Logging verbosity; logs are written to stderr
    #[arg(long, value_enum, value_name = "LEVEL", default_value = "warn")]
    pub log_level: LogLevel,

    /// Action IDs in deck order (case-sensitive)
    #[arg(value_name = "ACTION_ID", required = true)]
    pub actions: Vec<String>,
}

/// Supported log levels, in increasing verbosity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum LogLevel {
    Off,
    Error,
    Warn,
    Info,
    Debug,
    Trace,
}

impl From<LogLevel> for log::LevelFilter {
    fn from(level: LogLevel) -> Self {
        match level {
            LogLevel::Off => log::LevelFilter::Off,
            LogLevel::Error => log::LevelFilter::Error,
            LogLevel::Warn => log::LevelFilter::Warn,
            LogLevel::Info => log::LevelFilter::Info,
            LogLevel::Debug => log::LevelFilter::Debug,
            LogLevel::Trace => log::LevelFilter::Trace,
        }
    }
}

fn parse_non_negative_finite_f64(raw: &str) -> Result<f64, String> {
    let value = raw
        .parse::<f64>()
        .map_err(|_| format!("`{raw}` is not a valid number"))?;

    if !value.is_finite() {
        return Err(format!("`{raw}` must be finite"));
    }
    if value < 0.0 {
        return Err(format!("`{raw}` must be non-negative"));
    }

    Ok(value)
}
