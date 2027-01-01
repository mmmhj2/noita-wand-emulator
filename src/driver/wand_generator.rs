//! Converter from Spell deck to wands

use std::{borrow::Cow, cell::OnceCell};
use mlua::Lua;

const BLACKLISTED_SPELLS: [&'static str; 12] = [
    "CESSATION",
    // --- These spells are too unreliable to be emulated
    "ZETA",
    "ALL_SPELLS",
    "RANDOM_MODIFIER",
    "RANDOM_PROJECTILE",
    "RANDOM_SPELL",
    "RANDOM_STATIC_PROJECTILE",
    // --- TODO: Emulate these two spells with global patcher configuration.
    "IF_ENEMY",
    "IF_PROJECTILE",
    "IF_HALF",
    // --- TODO: These two spells uses a check to limit concurrent projectile entities.
    //           Maybe we can also emulate this behavior.
    "BLACK_HOLE_GIGA",
    "WHITE_HOLE_GIGA"
];

pub struct Spell {
    pub action_id: Cow<'static, str>,
    pub inventoryitem_id: OnceCell<i64>,
    pub uses_remaining: Option<i64>,
    pub identified: Option<bool>,
}

impl Spell {
    pub fn new(action_id: Cow<'static, str>) -> Self {
        Self {
            action_id,
            inventoryitem_id: OnceCell::new(),
            uses_remaining: None,
            identified: None,
        }
    }

    fn into_lua_script(self) -> String {
        format!(
            "_add_card_to_deck(\"{}\", {}, {}, {})",
            self.action_id,
            self.inventoryitem_id
                .get()
                .expect("inventoryitem_id should present when converting spell to Lua script"),
            self.uses_remaining.unwrap_or(-1),
            self.identified.unwrap_or(true)
        )
    }
}

pub struct WandGenerator {
    spells: Vec<Spell>,
}

impl WandGenerator {
    pub fn new() -> Self {
        Self { spells: vec![] }
    }

    /// Move spells into the driver, assigning inventory item ids if missing.
    pub fn with_spells(mut self, spells: impl Iterator<Item = Spell>) -> Self {
        self.spells = spells.collect();
        for (idx, spell) in self.spells.iter().enumerate() {
            spell
                .inventoryitem_id
                .set((idx + 1) as i64) // iiid 0 seems to be a sentinel value
                .expect("inventoryitem_id should not present until assigned to Driver");
        }
        self
    }

    pub fn build_lua_script(self) -> String {
        let spell_scripts: String = self
            .spells
            .into_iter()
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

    /// Validate all deck action IDs against Lua's loaded `actions` table.
    pub fn validate_actions(&self, lua: &Lua) -> anyhow::Result<()> {
        use std::collections::HashSet;
        use mlua::Table;

        let actions = lua
            .globals()
            .get::<Table>("actions")
            .map_err(|error| anyhow::anyhow!("failed to read Lua `actions` table: {error}"))?;

        let mut known_ids = HashSet::new();
        for action in actions.pairs::<mlua::Value, Table>() {
            let (_, action_table) = action.map_err(|error| {
                anyhow::anyhow!("failed to iterate Lua `actions` table: {error}")
            })?;
            let action_id = action_table
                .get::<String>("id")
                .map_err(|error| anyhow::anyhow!("failed to read an action `id`: {error}"))?;
            known_ids.insert(action_id);
        }

        let mut unknown_ids = Vec::new();
        let mut blacklisted_ids = Vec::new();
        let mut seen_unknown_ids = HashSet::new();
        for spell in &self.spells {
            let action_id = spell.action_id.as_ref();
            if !known_ids.contains(action_id) && seen_unknown_ids.insert(action_id) {
                unknown_ids.push(action_id);
            }
            if BLACKLISTED_SPELLS.contains(&action_id) {
                blacklisted_ids.push(action_id);
            }
        }

        if !unknown_ids.is_empty() {
            let list = unknown_ids
                .iter()
                .map(|id| format!("`{id}`"))
                .collect::<Vec<_>>()
                .join(", ");
            anyhow::bail!("unknown action ID(s): {list} (action IDs are case-sensitive)")
        }
        if !blacklisted_ids.is_empty() {
            let list = blacklisted_ids
                .iter()
                .map(|id| format!("`{id}`"))
                .collect::<Vec<_>>()
                .join(", ");
            log::warn!("Blacklisted spells found: {list}. Expect crashes or incorrect results.");
        }
        Ok(())
    }

    pub fn build_chunk<'a>(self, lua: &'a Lua) -> mlua::chunk::Chunk<'a> {
        let script = self.build_lua_script();
        lua.load(script)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const SPELLS: [&'static str; 2] = ["BLOOD_MAGIC", "SLOW_BULLET"];

    #[test]
    fn build_correct_string() {
        let driver = WandGenerator::new();
        let spells: Vec<Spell> = SPELLS
            .iter()
            .map(|name| Spell::new(std::borrow::Cow::Borrowed(name)))
            .collect();
        let script = driver.with_spells(spells.into_iter()).build_lua_script();
        print!("{}", script);
        assert!(script.contains("_add_card_to_deck(\"BLOOD_MAGIC\", 1, -1, true)"));
        assert!(script.contains("_add_card_to_deck(\"SLOW_BULLET\", 2, -1, true)"));
    }
}
