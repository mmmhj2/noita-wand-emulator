//! Bounce methods for tracing deck manupulation via Lua deck utility functions.

use mlua::{Function, Lua, MultiValue};

use crate::lua_vm::injection::{PostloadPatcher};

pub struct DeckUtilTrampoline {
    trampolines: Vec<String>
}

impl DeckUtilTrampoline {
    pub fn new() -> Self {
        Self {
            trampolines: vec![
                "order_deck".to_string(),
                "play_action".to_string(),
                "draw_action".to_string(),
                "draw_actions".to_string(),
                ]
        }
    }

    fn generated_trampolined_method_name(name: &str) -> String {
        let mut s = name.to_string();
        s.push_str("_original_dut");
        s
    }
}

impl PostloadPatcher for DeckUtilTrampoline {
    fn patch(&self, lua: &mlua::prelude::Lua) -> Result<(), anyhow::Error> {
        #[cfg(debug_assertions)]
        {
            for name in &self.trampolines {
                if lua.globals().get::<Function>(name.as_str()).is_err() {
                    log::error!("failed to find global function {}", name);
                }
            }
        }

        let assignments = self.trampolines.iter()
            .map(| name | format!("{} = {}\n", Self::generated_trampolined_method_name(&name), &name))
            .collect::<Vec<String>>()
            .concat();

        lua.load(assignments).exec()?;
        
        for name in &self.trampolines {
            let old_name = name.clone();
            let new_func = lua.create_function(move | ctx: &Lua, args: MultiValue | {
                log::trace!("Called {}", old_name);
                let orig_func = ctx.globals()
                    .get::<Function>(Self::generated_trampolined_method_name(&old_name))
                    .expect("trampolined function should exist");
                orig_func.call::<()>(args)
            })?;
            lua.globals().set(name.as_str(), new_func)?;
        }
        
        Ok(())
    }
}
