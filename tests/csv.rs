//! Test-orientated CSV table parser

use std::{fs, path::Path};

/// The documented type columns, in output order.
pub const DAMAGE_TYPES: [&str; 15] = [
    "melee",
    "projectile",
    "explosion",
    "electricity",
    "fire",
    "drill",
    "slice",
    "ice",
    "healing",
    "physics_hit",
    "radioactive",
    "poison",
    "overeating",
    "curse",
    "holy",
];

/// Parsed batch CSV addressed by documented column name.
///
/// The schema is expected to grow, so tests should not encode column indices or
/// row widths. Only the dedicated schema contract test pins the layout.
///
/// Every current cell is numeric (`0`/`1` for booleans), so splitting on commas
/// is sufficient. Add a real CSV reader if string cells are ever introduced.
pub struct CsvTable {
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl CsvTable {
    /// The batch schema promised by the README, spelled out independently of
    /// `WandMetrics::csv_header` so accidental schema changes are caught here.
    pub fn documented_header() -> Vec<String> {
        let mut columns: Vec<String> = [
            "mana_cost",
            "reload_time",
            "attempted_reccheck",
            "failed_reccheck",
            "projectiles",
            "projectiles_full",
            "total_explosions",
            "max_explosion_radius",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect();
        columns.extend(
            DAMAGE_TYPES
                .iter()
                .map(|damage_type| format!("nominal_{damage_type}")),
        );
        columns.push("special_critical".to_owned());
        columns.extend(
            DAMAGE_TYPES
                .iter()
                .map(|damage_type| format!("expected_{damage_type}")),
        );
        columns.extend(["velocity_projectile_base", "velocity_projectile"].map(str::to_owned));
        columns
    }

    pub fn read(path: &Path) -> Self {
        let contents = fs::read_to_string(path).expect("batch output should be readable");
        assert!(contents.ends_with('\n'), "CSV should end with a newline");
        let mut lines = contents.lines();
        let header: Vec<String> = lines
            .next()
            .expect("CSV should have a header")
            .split(',')
            .map(str::to_owned)
            .collect();
        let rows: Vec<Vec<String>> = lines
            .map(|line| line.split(',').map(str::to_owned).collect())
            .collect();

        for (index, row) in rows.iter().enumerate() {
            assert_eq!(
                row.len(),
                header.len(),
                "CSV row {} should have one cell per column",
                index + 1
            );
        }
        let mut unique = header.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(
            unique.len(),
            header.len(),
            "CSV header should not contain duplicate column names: {header:?}"
        );

        Self { header, rows }
    }

    pub fn column(&self, name: &str) -> usize {
        self.header
            .iter()
            .position(|column| column == name)
            .unwrap_or_else(|| {
                panic!(
                    "CSV header should contain a `{name}` column: {:?}",
                    self.header
                )
            })
    }

    pub fn cell(&self, row: usize, column: &str) -> &str {
        let rows = &self.rows;
        let row = rows
            .get(row)
            .unwrap_or_else(|| panic!("CSV should have a row {row}, found {}", rows.len()));
        let value = &row[self.column(column)];
        value.as_str()
    }

    pub fn number(&self, row: usize, column: &str) -> f64 {
        self.cell(row, column).parse().unwrap_or_else(|error| {
            panic!("column `{column}` of row {row} should be numeric: {error}")
        })
    }
}
