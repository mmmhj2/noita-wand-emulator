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
    assert!(
        report.contains("\nAction call tree:\n(empty)\n"),
        "{report}"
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
    assert!(report.contains("\n\nAction call tree:\n"), "{report}");
    assert!(
        report.contains("ActionStackFrame { id: \"DIVIDE_4\""),
        "action trace should include the first card: {report}"
    );
    assert!(report.contains("\n\nProjectile call tree:\n"), "{report}");
    assert!(report.contains("ProjectileStateGroup(Initial)"), "{report}");
    assert!(
        report.contains(
            "ProjectileSpawn(\"data/entities/projectiles/deck/light_bullet.xml\")"
        ),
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
        report.contains("\t\tNominalDamage: NominalDamage {"),
        "{report}"
    );
    assert!(
        report.contains("\t\tCriticalDamage: Independent("),
        "{report}"
    );
    assert!(
        report.contains("\t\tMaximalVelocityDamage: NotApplicable"),
        "{report}"
    );
    assert!(
        report.matches("\t\tNominalDamage: NominalDamage {").count() > 1,
        "damage should be reported for each recorded projectile spawn: {report}"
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
