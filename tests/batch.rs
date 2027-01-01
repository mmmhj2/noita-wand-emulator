use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

mod csv;

const BIN: &str = env!("CARGO_BIN_EXE_noita-rust-intepreter");

struct Workspace {
    dir: PathBuf,
    input: PathBuf,
    output: PathBuf,
}

impl Workspace {
    fn new(name: &str, contents: impl AsRef<[u8]>) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "noita-emulator-batch-{}-{name}",
            std::process::id()
        ));
        if dir.exists() {
            fs::remove_dir_all(&dir).expect("stale test directory should be removable");
        }
        fs::create_dir_all(&dir).expect("test directory should be creatable");
        let input = dir.join("wands.txt");
        let output = dir.join("metrics.csv");
        fs::write(&input, contents).expect("test input should be writable");
        Self { dir, input, output }
    }

    fn run(&self, extra_args: &[&str]) -> Output {
        let mut command = Command::new(BIN);
        command
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .args(["--log-level", "off"])
            .args(extra_args)
            .arg("--batch")
            .arg(&self.input)
            .arg("--output")
            .arg(&self.output);
        command.output().expect("batch command should run")
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn run_raw(args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Output {
    Command::new(BIN)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .expect("command should run")
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout should be UTF-8")
}

fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr should be UTF-8")
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-12,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn batch_writes_the_documented_schema() {
    let workspace = Workspace::new("schema", "LIGHT_BULLET\n");
    let output = workspace.run(&[]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    assert_eq!(stdout(&output), "");
    assert_eq!(stderr(&output), "");

    let table = csv::CsvTable::read(&workspace.output);
    let expected = csv::CsvTable::documented_header();
    assert_eq!(expected.len(), 39, "the documented schema has 39 columns");
    assert_eq!(table.header, expected);
    assert_eq!(table.rows.len(), 1);
}

#[test]
fn batch_reports_damage_for_initial_and_triggered_projectiles() {
    let workspace = Workspace::new(
        "damage",
        "LIGHT_BULLET\nLIGHT_BULLET_TRIGGER LIGHT_BULLET\n",
    );
    let output = workspace.run(&["--trace-actions", "--trace-projectiles", "--damage"]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    assert_eq!(stdout(&output), "", "batch mode should not print a report");
    assert_eq!(stderr(&output), "");

    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.rows.len(), 2, "two wands");

    assert_eq!(table.cell(0, "mana_cost"), "5");
    assert_eq!(table.cell(0, "reload_time"), "40");
    assert_eq!(table.cell(0, "projectiles"), "1");
    assert_eq!(table.cell(0, "projectiles_full"), "1");
    assert_eq!(table.cell(0, "special_critical"), "0");
    assert_close(table.number(0, "nominal_projectile"), 0.12);
    assert_close(table.number(0, "expected_projectile"), 0.144);
    assert_close(table.number(0, "nominal_melee"), 0.0);
    assert_close(table.number(0, "expected_melee"), 0.0);
    assert_close(table.number(0, "velocity_projectile_base"), 0.0);
    assert_close(table.number(0, "velocity_projectile"), 0.0);

    assert_eq!(table.cell(1, "projectiles"), "1");
    assert_eq!(
        table.cell(1, "projectiles_full"),
        "2",
        "the trigger adds one projectile"
    );
    assert_close(table.number(1, "nominal_projectile"), 0.24);
    assert_close(table.number(1, "expected_projectile"), 0.288);
}

#[test]
fn special_crit_wands_are_marked_and_matched_modifiers_are_guaranteed() {
    let workspace = Workspace::new(
        "special",
        "HITFX_CRITICAL_BLOOD SLOW_BULLET\n\
         HITFX_CRITICAL_WATER BURST_2 SLOW_BULLET MATERIAL_WATER\n\
         CRITICAL_HIT SLOW_BULLET\n\
         LIGHT_BULLET_TRIGGER HITFX_CRITICAL_BLOOD LIGHT_BULLET\n",
    );
    let output = workspace.run(&[]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.rows.len(), 4);

    // Unmatched special crit: 1% effective chance, 5x critical damage.
    assert_eq!(table.cell(0, "special_critical"), "1");
    assert_close(table.number(0, "nominal_projectile"), 0.45);
    assert_close(table.number(0, "expected_projectile"), 0.468);

    // The group supplies the matching stain, so the critical is guaranteed.
    assert_eq!(table.cell(1, "special_critical"), "1");
    assert_close(table.number(1, "nominal_projectile"), 0.45);
    assert_close(table.number(1, "expected_projectile"), 2.25);

    // Ordinary modifier: 15% effective chance, 5x critical damage.
    assert_eq!(table.cell(2, "special_critical"), "0");
    assert_close(table.number(2, "nominal_projectile"), 0.45);
    assert_close(table.number(2, "expected_projectile"), 0.72);

    // The modifier belongs to a triggered group, not just the root state.
    assert_eq!(table.cell(3, "special_critical"), "1");
    assert_eq!(table.cell(3, "projectiles"), "1");
    assert_eq!(table.cell(3, "projectiles_full"), "2");
}

#[test]
fn zero_mana_reports_no_projectiles_and_no_damage() {
    let workspace = Workspace::new("zero", "LIGHT_BULLET\n");
    let output = workspace.run(&["--mana", "0"]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.rows.len(), 1);
    assert_eq!(table.cell(0, "mana_cost"), "0");
    assert_eq!(table.cell(0, "reload_time"), "40");
    assert_eq!(table.cell(0, "attempted_reccheck"), "0");
    assert_eq!(table.cell(0, "failed_reccheck"), "0");
    assert_eq!(table.cell(0, "projectiles"), "0");
    assert_eq!(table.cell(0, "projectiles_full"), "0");
    assert_eq!(table.cell(0, "special_critical"), "0");
    for damage_type in csv::DAMAGE_TYPES {
        assert_eq!(
            table.cell(0, &format!("nominal_{damage_type}")),
            "0",
            "nominal_{damage_type} should be zero"
        );
        assert_eq!(
            table.cell(0, &format!("expected_{damage_type}")),
            "0",
            "expected_{damage_type} should be zero"
        );
    }
    for column in ["velocity_projectile_base", "velocity_projectile"] {
        assert_eq!(table.cell(0, column), "0", "{column} should be zero");
    }
}

#[test]
fn each_wand_starts_with_the_configured_mana() {
    let workspace = Workspace::new("reset", "RUBBER_BALL\nRUBBER_BALL\n");
    let output = workspace.run(&["--mana", "5"]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.rows.len(), 2);
    assert_eq!(
        table.rows[0], table.rows[1],
        "each wand should start from the same state"
    );
    assert_eq!(table.cell(0, "mana_cost"), "5");
    let base = table.number(0, "velocity_projectile_base");
    let velocity = table.number(0, "velocity_projectile");
    assert!(base > 0.0, "RUBBER_BALL should have velocity damage");
    assert!(
        velocity > base,
        "maximum velocity damage should exceed the base value"
    );
}

#[test]
fn configured_mana_below_spell_cost_prevents_casting() {
    let workspace = Workspace::new("mana-limit", "RUBBER_BALL\n");
    let output = workspace.run(&["--mana", "4"]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.rows.len(), 1);
    assert_eq!(table.cell(0, "mana_cost"), "0");
    assert_eq!(table.cell(0, "projectiles"), "0");
    assert_eq!(table.cell(0, "projectiles_full"), "0");
    assert_close(table.number(0, "nominal_projectile"), 0.0);
}

#[test]
fn velocity_projectile_metrics_sum_across_projectiles() {
    let workspace = Workspace::new(
        "velocity-sum",
        "RUBBER_BALL\nBURST_2 RUBBER_BALL RUBBER_BALL\n",
    );
    let output = workspace.run(&["--mana", "10"]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.rows.len(), 2);

    assert_eq!(table.cell(0, "projectiles_full"), "1");
    assert_eq!(table.cell(1, "projectiles_full"), "2");
    let single_base = table.number(0, "velocity_projectile_base");
    let single_velocity = table.number(0, "velocity_projectile");
    assert!(single_base > 0.0, "RUBBER_BALL should have velocity damage");
    assert!(single_velocity > single_base);

    assert_close(
        table.number(1, "velocity_projectile_base"),
        2.0 * single_base,
    );
    assert_close(
        table.number(1, "velocity_projectile"),
        2.0 * single_velocity,
    );
}

#[test]
fn recursion_check_statistics_are_reported() {
    let workspace = Workspace::new(
        "reccheck",
        "LIGHT_BULLET\n\
         DIVIDE_2 LIGHT_BULLET\n\
         ALPHA ALPHA ALPHA LIGHT_BULLET\n",
    );
    let output = workspace.run(&[]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.rows.len(), 3);

    // A plain projectile never performs a recursion check.
    assert_eq!(table.cell(0, "attempted_reccheck"), "0");
    assert_eq!(table.cell(0, "failed_reccheck"), "0");

    // Divide By draws a recursive action, so it is checked once and passes.
    assert_eq!(table.cell(1, "attempted_reccheck"), "1");
    assert_eq!(table.cell(1, "failed_reccheck"), "0");

    // The ALPHA chain re-draws itself until the recursion limit rejects one
    // check. These counts are regression values for the current draw order.
    assert_eq!(table.cell(2, "attempted_reccheck"), "3");
    assert_eq!(table.cell(2, "failed_reccheck"), "1");
    assert_eq!(table.cell(2, "projectiles"), "0");
    assert_eq!(table.cell(2, "projectiles_full"), "0");
}

#[test]
fn input_accepts_bom_crlf_and_whitespace_separators() {
    let workspace = Workspace::new(
        "input",
        b"\xef\xbb\xbf  LIGHT_BULLET  \r\nLIGHT_BULLET_TRIGGER\tLIGHT_BULLET\r\n".as_slice(),
    );
    let output = workspace.run(&[]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.rows.len(), 2);
    assert_eq!(table.cell(0, "projectiles"), "1");
    assert_eq!(table.cell(0, "projectiles_full"), "1");
    assert_eq!(table.cell(1, "projectiles"), "1");
    assert_eq!(table.cell(1, "projectiles_full"), "2");
}

#[test]
fn empty_input_writes_only_the_header() {
    let workspace = Workspace::new("empty", "");
    let output = workspace.run(&[]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    assert_eq!(stdout(&output), "");
    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.header, csv::CsvTable::documented_header());
    assert!(table.rows.is_empty());
}

#[test]
fn a_bad_line_keeps_only_the_completed_prefix() {
    let workspace = Workspace::new("partial", "LIGHT_BULLET\nNO_SUCH_ACTION\nLIGHT_BULLET\n");
    fs::write(&workspace.output, "stale output\n").unwrap();

    let output = workspace.run(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    let error = stderr(&output);
    assert!(error.contains("line 2"), "{error}");
    assert!(error.contains("NO_SUCH_ACTION"), "{error}");
    assert!(!error.contains("panicked"), "{error}");

    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.rows.len(), 1, "only the first wand");
    assert_eq!(table.cell(0, "projectiles"), "1");
    assert_close(table.number(0, "nominal_projectile"), 0.12);
}

#[test]
fn a_blank_line_is_an_error_at_its_input_line() {
    let workspace = Workspace::new("blank", "LIGHT_BULLET\n\nLIGHT_BULLET\n");

    let output = workspace.run(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    assert!(
        stderr(&output).contains("line 2: expected at least one ACTION_ID"),
        "{}",
        stderr(&output)
    );
    let table = csv::CsvTable::read(&workspace.output);
    assert_eq!(table.rows.len(), 1);
}

#[test]
fn invalid_mode_combinations_are_usage_errors() {
    let workspace = Workspace::new("usage", "LIGHT_BULLET\n");

    let output = run_raw([
        OsStr::new("--batch"),
        workspace.input.as_os_str(),
        OsStr::new("--output"),
        workspace.output.as_os_str(),
        OsStr::new("LIGHT_BULLET"),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!workspace.output.exists());

    let output = run_raw([OsStr::new("--batch"), workspace.input.as_os_str()]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!workspace.output.exists());

    let output = run_raw([
        OsStr::new("--output"),
        workspace.output.as_os_str(),
        OsStr::new("LIGHT_BULLET"),
    ]);
    assert_eq!(output.status.code(), Some(2));
    assert!(!workspace.output.exists());
}

#[test]
fn setup_and_path_errors_leave_the_output_untouched() {
    let workspace = Workspace::new("setup", "LIGHT_BULLET\n");
    fs::write(&workspace.output, "keep me\n").unwrap();
    let missing_resources = workspace.dir.join("missing-resources");

    let output = workspace.run(&["--resources", missing_resources.to_str().unwrap()]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    assert_eq!(fs::read_to_string(&workspace.output).unwrap(), "keep me\n");

    let same_path = workspace.dir.join("same.txt");
    fs::write(&same_path, "LIGHT_BULLET\n").unwrap();
    let output = run_raw([
        OsStr::new("--log-level"),
        OsStr::new("off"),
        OsStr::new("--batch"),
        same_path.as_os_str(),
        OsStr::new("--output"),
        same_path.as_os_str(),
    ]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("same file"), "{}", stderr(&output));
    assert_eq!(fs::read_to_string(&same_path).unwrap(), "LIGHT_BULLET\n");
}
