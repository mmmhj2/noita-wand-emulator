Noita Wand Emulator
===

Leveraging `mlua` library for Lua interop with Rust, this software provides an
emulated environment for studying the internals of Noita wand mechanics. It
operates by:
1. emulating C++ engine APIs to run Lua scripts written for spells;
2. injecting trampolines into certain important Lua helper functions to provide
   more insight;
3. reimplementing some critcal Lua functions for even more detailed tracings.

Aside from the emulator, a damage solver is provided to reconstruct damage from
emulated projectile statistics.

TODO:
- [X] more structured and organized tracking (e.g. trigger action groups, per
  projectile damage, ECS mutation tracking);
- [ ] better emulated ECS interfaces, for more complex spells such as Blood to
  Power or even Spells to Power;
- [ ] even more control over internal mechanisms such as recursion limits;
- [X] cohesive and user-friendly CLI;

Build and Run
---
To build the project no more configuration is needed, and `cargo` itself should
be sufficent. However to run the emulator you must have a copy of Noita (or at
the very least the content of its unpacked data directory), and Lua scripts
must be set up correctly. Refer to `resources/README.md` for more details.

CLI
---
```text
noita-rust-intepreter [OPTIONS] <ACTION_ID>...
noita-rust-intepreter [OPTIONS] --batch <WAND_FILE> --output <OUTPUT>
```

In single-shot mode, `ACTION_ID` arguments are required, case-sensitive, and
define the deck order. The CLI runs exactly one `_start_shot(mana)` and
`_draw_actions_for_shot(true)` cycle. Batch mode evaluates one such first shot
for each wand line instead.

| Option | Meaning | Default |
| --- | --- | --- |
| `-r, --resources <DIR>` | Resource root containing `data/` | `resources` |
| `-m, --mana <NUMBER>` | Starting mana for one shot | `99999` |
| `--initial-hp <NUMBER>` | Initial emulated player HP | `1000000000` |
| `--initial-money <NUMBER>` | Initial emulated wallet money | `1000000000` |
| `--trace-actions` | Print the full action call tree | off |
| `--trace-projectiles` | Print the full projectile/state call tree | off |
| `--damage` | Print nominal, critical, and maximum velocity-dependent damage | off |
| `--log-level <LEVEL>` | `off`, `error`, `warn`, `info`, `debug`, or `trace` | `warn` |
| `--batch <WAND_FILE>` | Evaluate wands from a text file instead of `ACTION_ID` arguments; requires `--output` | — |
| `--output <OUTPUT>` | CSV destination in batch mode | — |
| `-h, --help` / `-V, --version` | Standard `clap` help/version | — |

Mana, HP, and money must be finite, non-negative numbers; zero is accepted.
Scientific notation is supported.

Examples:

```powershell
# Basic one-shot summary
cargo run -- LIGHT_BULLET

# Override starting mana and ECS values
cargo run -- --mana 50 --initial-hp 1000 --initial-money 200 LIGHT_BULLET

# Full trace and direct-projectile damage report
cargo run -- --trace-actions --trace-projectiles --damage `
  DIVIDE_4 DIVIDE_10 DIVIDE_2 LIGHT_BULLET

# Specify a resource root elsewhere and suppress logs
cargo run -- --resources C:\path\to\Noita --log-level off LIGHT_BULLET
```

### Resource root

`--resources` points to a root directory that **contains** `data/`, not the
`data/` directory itself, mimicking Noita's behavior.

Before execution the CLI verifies that the directory is valid. Note that
damage evaluation requires projectile XML definitions from the data directory,
and will fail if no XML files can be found.

`--help` and `--version` do not touch the filesystem, so they work without resources.

### Exit codes

Expected runtime failures emit logs to stderr and exit with code `1`.

Invalid CLI usage exits with code `2`.

### Blacklisted spells

The following spells are blacklisted due to complexity of emulation. Invoking
them will not fail but produce a warning and possibly crash the emulator.

- Cessation (`CESSATION`);
- Zeta (`ZETA`);
- The End of Everything (`ALL_SPELLS`);
- Kolmisilmän Koipi's random spells:
  - Random Spell (`RANDOM_SPELL`);
  - Random Projectile Spell (`RANDOM_PROJECTILE`);
  - Random Modifier Spell (`RANDOM_MODIFIER`);
  - Random Static Projectile Spell (`RANDOM_STATIC_PROJECTILE`);
  - other random spells are not blacklisted but are discouraged due to the deterministic nature of the emulator.
- Requirement - Enemies (`IF_ENEMY`);
- Requirement - Projectile Spells (`IF_PROJECTILE`);
- Requirement - Every Other (`IF_HALF`);
- Omega Black Hole (`BLACK_HOLE_GIGA`);
- Omega White Hole (`WHITE_HOLE_GIGA`);

### Batch mode

To evaluate many wands in one process, invoke
```text
noita-rust-intepreter --batch <WAND_FILE> --output <OUTPUT>
```

`--batch` and `--output` are required together, and positional `ACTION_ID`
arguments are not accepted. `--trace-actions`, `--trace-projectiles`, and
`--damage` are ignored.

`--resources`, `--mana`, `--initial-hp`, `--initial-money`, and
`--log-level` still apply to every wand.

Each wand starts with a freshly reset deck and virtual machine, while the
initialized VM and projectile definitions are reused across the file.

#### Input

`WAND_FILE` must be UTF-8.

Each line contains exactly one wand: one or more case-sensitive `ACTION_ID`
tokens separated by ASCII whitespace. Leading and trailing whitespace is
ignored, and a final newline does not create an extra wand. Blank or
whitespace-only lines are rejected.

#### Output

`OUTPUT` is overwritten with a UTF-8 CSV file. It has a header and 41 columns,
in this order:

```text
mana_cost, reload_time,
attempted_reccheck, failed_reccheck,
projectiles, projectiles_full,
total_explosions, max_explosion_radius,
nominal_<type> (15 columns),
special_critical,expected_<type> (15 columns),
velocity_projectile_base, velocity_projectile
```

The 15 `<type>` columns use the names, in order:
`melee`, `projectile`, `explosion`, `electricity`, `fire`, `drill`, `slice`,
`ice`, `healing`, `physics_hit`, `radioactive`, `poison`, `overeating`, `curse`,
and `holy`. Every type column is always present, including zero-valued ones.

- `mana_cost` is starting mana minus mana remaining after the first shot.
- `reload_time` is the signed integer `reload_time` of the root shot state:
  the first projectile state in the initial group. It is not clamped. If no
  shot state was recorded, it is `0`.
- `attempted_reccheck` and `failed_reccheck` identify recursion check statistics
  of the wand. High percentage of failed recursion check generally means wasted
  recursive spells.
- `projectiles` counts spawn events directly in the initial shot group.
  `projectiles_full` counts all spawn events reached from that group,
  including those in nested trigger groups. Events, not distinct spell types,
  are counted.
- `total_explosions` stores the count of explosions in the shot. Can be zero.
- `max_explosion_radius` stores the maximal radius of all explosions in the
  shot. Can be zero, indicating no explosion.
- `nominal_<type>` sums nominal damage by type over all counted spawns,
  including triggered ones.
- `expected_<type>` sums expected damage by type over the same spawns. 
- `special_critical` is `1` when any counted group contains a recognized
  special critical modifier (burning, water, oil, or blood critical effects),
  whether or not its stain condition is met, and `0` otherwise. A matched
  modifier is included in the expected damage.
- `velocity_projectile_base` sums all expected projectile damage of velocity-
  dependent projectiles. This can be regarded as the base value of velocity-
  dependent damage evaluation.
- `velocity_projectile` sums maximal possible velocity-dependent projectile
  damage over applicable spawns. Inapplicable spawns contribute zero. This is
  calculated with the expected value of damage with critical hits.
