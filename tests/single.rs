use std::process::{Command, Output};

fn command() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_noita-rust-intepreter"));
    command.current_dir(env!("CARGO_MANIFEST_DIR"));
    command
}

fn run_args(args: &[&str]) -> Output {
    command()
        .args(args)
        .output()
        .expect("the CLI binary should be runnable")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout should be UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr should be UTF-8")
}

fn assert_summary_section_is_terminated(report: &str) {
    let lines: Vec<&str> = report.lines().collect();
    let draws = lines
        .iter()
        .position(|line| line.starts_with("Attempted draws: "))
        .unwrap_or_else(|| panic!("report should include draw statistics: {report}"));
    let reccheck = lines
        .iter()
        .position(|line| line.starts_with("Attempted recursion checks: "))
        .unwrap_or_else(|| panic!("report should include recursion-check statistics: {report}"));
    assert_eq!(
        draws + 1,
        reccheck,
        "draw statistics should immediately precede recursion-check statistics: {report}"
    );
    assert!(
        lines[reccheck].ends_with(" of which failed"),
        "unexpected recursion-check statistics line: {report}"
    );
    assert_eq!(
        lines.get(reccheck + 1).copied(),
        Some(""),
        "statistics should be followed by a blank line: {report}"
    );
}

#[test]
fn zero_mana_reports_empty_action_tree_and_no_damage_targets() {
    let output = run_args(&[
        "--log-level",
        "off",
        "--mana",
        "0",
        "--trace-actions",
        "--trace-projectiles",
        "--damage",
        "LIGHT_BULLET",
    ]);

    assert!(
        output.status.success(),
        "command should succeed, stderr: {}",
        stderr(&output)
    );
    let report = stdout(&output);
    assert!(
        report.starts_with("Starting mana: 0\nMana cost: 0\nProjectile spawns: 0\n"),
        "{report}"
    );
    assert_summary_section_is_terminated(&report);
    assert!(
        report.contains("of which failed\n\nAction call tree:\n(empty)\n"),
        "statistics should be followed by a blank line and the empty action tree: {report}"
    );
    assert!(
        report.contains("\nProjectile call tree:\nProjectileStateGroup(Initial)\n"),
        "{report}"
    );
    assert!(!report.contains("ProjectileSpawn("), "{report}");
    assert!(
        report.contains(
            "\nDamage (all recorded projectile-state groups):\nInitial\n\t(no projectile spawns)\n"
        ),
        "{report}"
    );
    assert!(
        output.stderr.is_empty(),
        "stderr should be empty: {}",
        stderr(&output)
    );
}

#[test]
fn summary_report_lists_statistics_and_ends_with_a_newline() {
    let output = run_args(&["--log-level", "off", "LIGHT_BULLET"]);

    assert!(
        output.status.success(),
        "command should succeed, stderr: {}",
        stderr(&output)
    );
    assert_eq!(
        stdout(&output),
        "Starting mana: 99999\n\
         Mana cost: 5\n\
         Projectile spawns: 1\n\
         Attempted draws: 1 (1 actions), 0 (0 actions) of which failed.\n\
         Attempted recursion checks: 0, 0 of which failed\n"
    );
    assert!(
        output.stderr.is_empty(),
        "stderr should be empty: {}",
        stderr(&output)
    );
}

#[test]
fn full_report_contains_traces_and_damage() {
    let output = run_args(&[
        "--log-level",
        "off",
        "--trace-actions",
        "--trace-projectiles",
        "--damage",
        "DIVIDE_4",
        "DIVIDE_10",
        "DIVIDE_2",
        "LIGHT_BULLET",
    ]);

    assert!(
        output.status.success(),
        "command should succeed, stderr: {}",
        stderr(&output)
    );

    let report = stdout(&output);
    assert!(report.starts_with("Starting mana: 99999\n"), "{report}");
    assert_summary_section_is_terminated(&report);
    assert!(
        report.contains("of which failed\n\nAction call tree:\n"),
        "statistics should be followed by a blank line and the action tree: {report}"
    );
    assert!(
        report.contains("ActionStackFrame { id: \"DIVIDE_4\""),
        "action trace should include the first card: {report}"
    );
    assert!(report.contains("\n\nProjectile call tree:\n"), "{report}");
    assert!(report.contains("ProjectileStateGroup(Initial)"), "{report}");
    assert!(
        report.contains("ProjectileSpawn(\"data/entities/projectiles/deck/light_bullet.xml\")"),
        "projectile trace should include spawned light bullets: {report}"
    );
    assert!(
        report.contains("\n\nDamage (all recorded projectile-state groups):\nInitial\n"),
        "{report}"
    );
    assert!(
        report.contains("\n\tdata/entities/projectiles/deck/light_bullet.xml:\n"),
        "{report}"
    );
    assert!(
        report.contains("NominalDamage: NominalDamage {"),
        "{report}"
    );
    assert!(report.contains("CriticalDamage: Independent("), "{report}");
    assert!(
        report.contains("MaximalVelocityDamage: NotApplicable"),
        "{report}"
    );
    let projectile_spawns = report.matches("ProjectileSpawn(").count();
    assert!(
        projectile_spawns > 1,
        "the trace should list the spawned projectiles: {report}"
    );
    assert_eq!(
        report.matches("NominalDamage: NominalDamage {").count(),
        projectile_spawns,
        "damage should be reported for every recorded projectile spawn: {report}"
    );
    assert!(
        output.stderr.is_empty(),
        "stderr should be empty: {}",
        stderr(&output)
    );
}

#[test]
fn damage_report_includes_nested_trigger_groups() {
    let output = run_args(&[
        "--log-level",
        "off",
        "--damage",
        "LIGHT_BULLET_TRIGGER",
        "LIGHT_BULLET",
    ]);

    assert!(
        output.status.success(),
        "command should succeed, stderr: {}",
        stderr(&output)
    );

    let report = stdout(&output);
    assert!(
        report.contains(
            "\nDamage (all recorded projectile-state groups):\nInitial\n\t\
             data/entities/projectiles/deck/light_bullet.xml:\n"
        ),
        "{report}"
    );
    assert!(
        report.contains(
            "\n\t\tTriggerHitWorld\n\t\t\t\
             data/entities/projectiles/deck/light_bullet.xml:\n\t\t\t\t\
             NominalDamage: NominalDamage {"
        ),
        "the triggered projectile should be solved in its own group: {report}"
    );
    assert!(
        output.stderr.is_empty(),
        "stderr should be empty: {}",
        stderr(&output)
    );
}

#[test]
fn unknown_actions_fail_together_before_reporting() {
    let output = run_args(&[
        "--log-level",
        "off",
        "NO_SUCH_ACTION",
        "LIGHT_BULLET",
        "ALSO_MISSING",
    ]);

    assert_eq!(output.status.code(), Some(1));
    assert!(
        output.stdout.is_empty(),
        "stdout should be empty: {}",
        stdout(&output)
    );

    let error = stderr(&output);
    assert!(error.contains("unknown action ID"), "{error}");
    assert!(error.contains("NO_SUCH_ACTION"), "{error}");
    assert!(error.contains("ALSO_MISSING"), "{error}");
    assert!(!error.contains("panicked"), "{error}");
}

#[test]
fn invalid_numbers_are_clap_usage_errors() {
    let output = run_args(&["--mana", "-1", "LIGHT_BULLET"]);

    assert_eq!(output.status.code(), Some(2));
    assert!(
        output.stdout.is_empty(),
        "stdout should be empty: {}",
        stdout(&output)
    );

    let error = stderr(&output);
    assert!(error.contains("non-negative"), "{error}");
    assert!(!error.contains("panicked"), "{error}");
}
