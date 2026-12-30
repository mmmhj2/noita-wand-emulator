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
- [ ] cohesive and user-friendly CLI;

Build and Run
---
To build the project no more configuration is needed, and `cargo` itself should
be sufficent. However to run the emulator you must have a copy of Noita (or
at the very least the content of its unpacked data directory), and Lua scripts
must be set up correctly. Refer to resources/README.md for more details.
