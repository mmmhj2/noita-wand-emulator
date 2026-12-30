This directory contains a copy of necessary lua scripts extracted from Noita.
In general you should pass this directory to the CLI's `--resources` option.

Contents of this directory are not re-distributed due to copyright concerns. To
recreate it, copy lua scripts (`.../Nolla_Games_Noita/data/...`) here
(`resources/data/...`). To extract the data, run Noita executable with
`-wizard_unpak` argument.

The following scripts are necessary for the emulator to work:
 - wand scripts (`/data/scripts/gun/...`)
 - utility script (`/data/scripts/lib/utilities.lua`)

The following files contains projectile information, and are necessary for
the damage solver to work:
 - projectile definitions (`/data/entities/projectiles/...`)

For development, you might also need documentations for Lua API and components.
You can find them in the installation directory of Noita:
 - `Noita\tools_modding\lua_api_documentation.txt` for C++ side Lua callbacks.
 - `Noita\tools_modding\component_documentation.txt` for components.
 - you may also find [Wiki pages](https://noita.wiki.gg/wiki/Modding) useful.
