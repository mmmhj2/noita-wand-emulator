use std::{
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    process::{Command, Output},
};

use noita_rust_intepreter::driver::wand_metrics::WandMetrics;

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

fn csv_rows(path: &Path) -> Vec<Vec<String>> {
    let contents = fs::read_to_string(path).expect("batch output should be readable");
    assert!(contents.ends_with('\n'), "CSV should end with a newline");
    contents
        .lines()
        .map(|line| line.split(',').map(str::to_owned).collect())
        .collect()
}

fn cell(rows: &[Vec<String>], row: usize, column: usize) -> &str {
    rows[row][column].as_str()
}

fn number(rows: &[Vec<String>], row: usize, column: usize) -> f64 {
    cell(rows, row, column)
        .parse()
        .unwrap_or_else(|error| panic!("column {column} of row {row} should be numeric: {error}"))
}

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-12,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn batch_writes_fixed_schema_and_expected_damage() {
    let workspace = Workspace::new(
        "schema",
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

    let rows = csv_rows(&workspace.output);
    assert_eq!(rows.len(), 3, "header plus two wands");
    assert!(rows.iter().all(|row| row.len() == 37));

    let header = &rows[0];
    assert_eq!(
        &header[..4],
        [
            "mana_cost",
            "reload_time",
            "projectiles",
            "projectiles_full"
        ]
    );
    assert_eq!(header[4], "nominal_melee");
    assert_eq!(header[5], "nominal_projectile");
    assert_eq!(header[18], "nominal_holy");
    assert_eq!(header[19], "special_critical");
    assert_eq!(header[20], "expected_melee");
    assert_eq!(header[21], "expected_projectile");
    assert_eq!(header[34], "expected_holy");
    assert_eq!(header[35], "velocity_projectile_base");
    assert_eq!(header[36], "velocity_projectile");

    assert_eq!(cell(&rows, 1, 0), "5");
    assert_eq!(cell(&rows, 1, 1), "40");
    assert_eq!(cell(&rows, 1, 2), "1");
    assert_eq!(cell(&rows, 1, 3), "1");
    assert_eq!(cell(&rows, 1, 19), "0");
    assert_close(number(&rows, 1, 5), 0.12);
    assert_close(number(&rows, 1, 21), 0.144);
    assert_close(number(&rows, 1, 36), 0.0);

    assert_eq!(cell(&rows, 2, 2), "1");
    assert_eq!(cell(&rows, 2, 3), "2", "the trigger adds one projectile");
    assert_close(number(&rows, 2, 5), 0.24);
    assert_close(number(&rows, 2, 21), 0.288);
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
    let rows = csv_rows(&workspace.output);
    assert_eq!(rows.len(), 5);

    // Unmatched special crit: 1% effective chance, 5x critical damage.
    assert_eq!(cell(&rows, 1, 19), "1");
    assert_close(number(&rows, 1, 5), 0.45);
    assert_close(number(&rows, 1, 21), 0.468);

    // The group supplies the matching stain, so the critical is guaranteed.
    assert_eq!(cell(&rows, 2, 19), "1");
    assert_close(number(&rows, 2, 5), 0.45);
    assert_close(number(&rows, 2, 21), 2.25);

    // Ordinary modifier: 15% effective chance, 5x critical damage.
    assert_eq!(cell(&rows, 3, 19), "0");
    assert_close(number(&rows, 3, 5), 0.45);
    assert_close(number(&rows, 3, 21), 0.72);

    // The modifier belongs to a triggered group, not just the root state.
    assert_eq!(cell(&rows, 4, 19), "1");
    assert_eq!(cell(&rows, 4, 2), "1");
    assert_eq!(cell(&rows, 4, 3), "2");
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
    let rows = csv_rows(&workspace.output);
    assert_eq!(rows.len(), 2);
    assert_eq!(cell(&rows, 1, 0), "0");
    assert_eq!(cell(&rows, 1, 1), "40");
    assert_eq!(cell(&rows, 1, 2), "0");
    assert_eq!(cell(&rows, 1, 3), "0");
    assert_eq!(cell(&rows, 1, 19), "0");
    for column in 4..19 {
        assert_eq!(cell(&rows, 1, column), "0", "nominal column {column}");
    }
    for column in 20..36 {
        assert_eq!(
            cell(&rows, 1, column),
            "0",
            "damage/velocity column {column}"
        );
    }
}

#[test]
fn velocity_maxima_sum_and_each_wand_starts_with_the_configured_mana() {
    let workspace = Workspace::new("velocity", "RUBBER_BALL\nRUBBER_BALL\n");
    let output = workspace.run(&["--mana", "5"]);

    assert!(
        output.status.success(),
        "command should succeed: {}",
        stderr(&output)
    );
    let rows = csv_rows(&workspace.output);
    assert_eq!(rows.len(), 3);
    assert_eq!(
        rows[1], rows[2],
        "each wand should start from the same state"
    );
    assert_eq!(cell(&rows, 1, 0), "5");
    assert!(number(&rows, 1, 35) > 0.0);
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
    let rows = csv_rows(&workspace.output);
    assert_eq!(rows.len(), 3);
    assert_eq!(cell(&rows, 1, 2), "1");
    assert_eq!(cell(&rows, 1, 3), "1");
    assert_eq!(cell(&rows, 2, 2), "1");
    assert_eq!(cell(&rows, 2, 3), "2");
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
    let contents = fs::read_to_string(&workspace.output).unwrap();
    assert_eq!(contents, format!("{}\n", WandMetrics::csv_header()));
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

    let rows = csv_rows(&workspace.output);
    assert_eq!(rows.len(), 2, "header and only the first wand");
    assert_eq!(cell(&rows, 1, 2), "1");
    assert_close(number(&rows, 1, 5), 0.12);
    assert!(
        !fs::read_to_string(&workspace.output)
            .unwrap()
            .contains("stale")
    );
}

#[test]
fn a_blank_line_is_an_error_at_its_input_line() {
    let workspace = Workspace::new("blank", "LIGHT_BULLET\n\nLIGHT_BULLET\n");

    let output = workspace.run(&[]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("line 2"), "{}", stderr(&output));
    let rows = csv_rows(&workspace.output);
    assert_eq!(rows.len(), 2);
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
