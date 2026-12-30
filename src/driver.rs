//! Driver for generating wands

use std::{borrow::Cow, cell::OnceCell};

use mlua::Lua;

pub struct Spell {
    pub action_id: Cow<'static, str>,
    pub inventoryitem_id: OnceCell<i64>,
    pub uses_remaining: Option<i64>,
    pub identified: Option<bool>
}

impl Spell {
    pub fn new(action_id: Cow<'static, str>) -> Self {
        Self {
            action_id,
            inventoryitem_id: OnceCell::new(),
            uses_remaining: None,
            identified: None
        }
    }

    fn into_lua_script(self) -> String {
        format!(
            "_add_card_to_deck(\"{}\", {}, {}, {})",
            self.action_id,
            self.inventoryitem_id.get()
                .expect("inventoryitem_id should present when converting spell to Lua script"),
            self.uses_remaining.unwrap_or(-1),
            self.identified.unwrap_or(true)
        )
    }
}

pub struct Driver {
    spells: Vec<Spell>
}

impl Driver {
    pub fn new() -> Self {
        Self { spells: vec![] }
    }

    /// Move spells into the driver, assigning inventory item ids if missing.
    pub fn with_spells(mut self, spells: impl Iterator<Item = Spell>) -> Self {
        self.spells = spells.collect();
        for (idx, spell) in self.spells.iter().enumerate() {
            spell.inventoryitem_id
                .set((idx + 1) as i64)      // iiid 0 seems to be a sentinel value
                .expect("inventoryitem_id should not present until assigned to Driver");
        }
        self
    }

    pub fn build_lua_script(self) -> String {
        let spell_scripts: String = self.spells.into_iter()
            .map(|s| format!("{}\n", s.into_lua_script()))
            .collect();

        format!(
            r#"state_from_game = {{}}
ConfigGunActionInfo_Init(state_from_game)
_clear_deck(false)
{}"#,
            spell_scripts
        )
    }

    pub fn build_chunk<'a>(self, lua: &'a Lua) -> mlua::chunk::Chunk<'a> {
        #[cfg(debug_assertions)]
        {
            // Check for spell names
            use mlua::Table;
            let actions = lua.globals()
                .get::<Table>("actions")
                .expect("`action` table should be created by Lua script");

            for spell in &self.spells {
                let spell_name = &spell.action_id;
                let mut found = false;
                for action in actions.pairs::<mlua::Value, Table>() {
                    let action_table = action.expect("action table should exist").1;
                    let action_id = action_table
                        .get::<String>("id")
                        .expect("`action.id` should present");
                    if action_id.as_str() == spell_name.as_ref() {
                        found = true;
                    }
                }
                
                if !found {
                    log::error!("Spell {} not found.", spell_name);
                }
            }
            
        }

        let script = self.build_lua_script();
        lua.load(script)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const SPELLS: [&'static str; 2] = [
        "BLOOD_MAGIC",
        "SLOW_BULLET"
    ];

    #[test]
    fn build_correct_string() {
        let driver = Driver::new();
        let spells: Vec<Spell> = SPELLS.iter()
            .map(|name| Spell::new(std::borrow::Cow::Borrowed(name)))
            .collect();
        let script = driver.with_spells(spells.into_iter())
            .build_lua_script();
        print!("{}", script);
        assert!(script.contains("_add_card_to_deck(\"BLOOD_MAGIC\", 1, -1, true)"));
        assert!(script.contains("_add_card_to_deck(\"SLOW_BULLET\", 2, -1, true)"));
    }
}
