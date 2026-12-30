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
```

`ACTION_ID` arguments are required, case-sensitive, and define the deck order.
The CLI runs exactly one `_start_shot(mana)` and
`_draw_actions_for_shot(true)` cycle.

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

`--resources` points to a root directory that **contains** `data/`; it is not the
`data/` directory itself. Before execution the CLI checks that the root exists,
is a directory, and has `data/scripts/gun/gun.lua`. `--damage` also lazily loads
projectile XML definitions from that root. `--help` and `--version` do not touch
the filesystem, so they work without resources.

### Output and errors

The default report goes to stdout and contains starting mana, remaining mana,
mana cost, and the total number of recorded projectile spawns. `--trace-actions`
and `--trace-projectiles` independently add tab-indented call-tree sections;
an empty tree is printed as `(empty)`.

Logs go to stderr and are controlled by `--log-level`. Expected runtime failures
also go to stderr with contextual errors and exit code `1`; invalid CLI usage
exits with code `2`. Unknown action IDs are all reported together before any
deck Lua is generated.

### Damage scope

`--damage` reports `NominalDamage`, `CriticalDamage`, and
`MaximalVelocityDamage` (or `NotApplicable`) for each **direct projectile spawn
under the initial shot's root projectile-state group**. It does not aggregate
across damage types or conditional/stained outcomes, and it does not solve
projectiles spawned later by trigger groups. Required projectile definitions are
validated before solving so missing XML definitions produce an error rather
than a panic.
