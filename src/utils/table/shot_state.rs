//! Shot state submitted to the C++ engine.
//!
//! The Lua side is defined by `ConfigGunActionInfo_Init()` and
//! `ConfigGunActionInfo_PassToGame()` in `gunaction_generated.lua`. The
//! generated function passes the fields positionally.
//!
//! See also https://noita.wiki.gg/wiki/Documentation:_ConfigGunActionInfo
//!
//! Damages in the Lua script are scale down to 1/25 for some reason, and the
//! raw numbers may deviate from in-game display.

use mlua::{FromLuaMulti, Value};

use crate::utils::table::utils::{LuaArguments, LuaDecodeError};

/// Number of arguments passed by `ConfigGunActionInfo_PassToGame()`.
pub(crate) const SHOT_STATE_ARGUMENT_COUNT: usize = 65;

#[derive(Debug, Clone, PartialEq)]
pub struct ShotState {
    pub action_id: String,
    pub action_name: String,
    pub action_description: String,
    pub action_sprite_filename: String,
    pub action_unidentified_sprite_filename: String,
    pub action_type: i64,
    pub action_spawn_level: String,
    pub action_spawn_probability: String,
    pub action_spawn_requires_flag: String,
    pub action_spawn_manual_unlock: bool,
    pub action_max_uses: i64,
    pub custom_xml_file: String,
    pub action_mana_drain: f64,
    pub action_is_dangerous_blast: bool,
    pub action_draw_many_count: i64,
    pub action_ai_never_uses: bool,
    pub action_never_unlimited: bool,
    pub state_shuffled: bool,
    pub state_cards_drawn: i64,
    pub state_discarded_action: bool,
    pub state_destroyed_action: bool,
    pub fire_rate_wait: i64,
    pub speed_multiplier: f64,
    pub child_speed_multiplier: f64,
    pub dampening: f64,
    pub explosion_radius: f64,
    pub spread_degrees: f64,
    pub pattern_degrees: f64,
    pub screenshake: f64,
    pub recoil: f64,
    pub damage_melee_add: f64,
    pub damage_projectile_add: f64,
    pub damage_electricity_add: f64,
    pub damage_fire_add: f64,
    pub damage_explosion_add: f64,
    pub damage_ice_add: f64,
    pub damage_slice_add: f64,
    pub damage_healing_add: f64,
    pub damage_curse_add: f64,
    pub damage_drill_add: f64,
    pub damage_null_all: f64,
    pub damage_critical_chance: i64,
    pub damage_critical_multiplier: f64,
    pub explosion_damage_to_materials: f64,
    pub knockback_force: f64,
    pub reload_time: i64,
    pub lightning_count: i64,
    pub material: String,
    pub material_amount: i64,
    pub trail_material: String,
    pub trail_material_amount: i64,
    pub bounces: i64,
    pub gravity: f64,
    pub light: f64,
    pub blood_count_multiplier: f64,
    pub gore_particles: i64,
    pub ragdoll_fx: i64,
    pub friendly_fire: bool,
    pub physics_impulse_coeff: f64,
    pub lifetime_add: i64,
    pub sprite: String,
    pub extra_entities: String,
    pub game_effect_entities: String,
    pub sound_loop_tag: String,
    pub projectile_file: String,
}
pub type ConfigGunActionInfo = ShotState;

impl Default for ShotState {
    fn default() -> Self {
        // Keep these in sync with ConfigGunActionInfo_Init(). In particular,
        // most zero-initialized fields are intentional, but max uses, mana,
        // the multipliers and the unidentified sprite have non-zero defaults.
        Self {
            action_id: String::new(),
            action_name: String::new(),
            action_description: String::new(),
            action_sprite_filename: String::new(),
            action_unidentified_sprite_filename: "data/ui_gfx/gun_actions/unidentified.png"
                .to_owned(),
            action_type: 0,
            action_spawn_level: String::new(),
            action_spawn_probability: String::new(),
            action_spawn_requires_flag: String::new(),
            action_spawn_manual_unlock: false,
            action_max_uses: -1,
            custom_xml_file: String::new(),
            action_mana_drain: 10.0,
            action_is_dangerous_blast: false,
            action_draw_many_count: 0,
            action_ai_never_uses: false,
            action_never_unlimited: false,
            state_shuffled: false,
            state_cards_drawn: 0,
            state_discarded_action: false,
            state_destroyed_action: false,
            fire_rate_wait: 0,
            speed_multiplier: 1.0,
            child_speed_multiplier: 1.0,
            dampening: 1.0,
            explosion_radius: 0.0,
            spread_degrees: 0.0,
            pattern_degrees: 0.0,
            screenshake: 0.0,
            recoil: 0.0,
            damage_melee_add: 0.0,
            damage_projectile_add: 0.0,
            damage_electricity_add: 0.0,
            damage_fire_add: 0.0,
            damage_explosion_add: 0.0,
            damage_ice_add: 0.0,
            damage_slice_add: 0.0,
            damage_healing_add: 0.0,
            damage_curse_add: 0.0,
            damage_drill_add: 0.0,
            damage_null_all: 0.0,
            damage_critical_chance: 0,
            damage_critical_multiplier: 0.0,
            explosion_damage_to_materials: 0.0,
            knockback_force: 0.0,
            reload_time: 0,
            lightning_count: 0,
            material: String::new(),
            material_amount: 0,
            trail_material: String::new(),
            trail_material_amount: 0,
            bounces: 0,
            gravity: 0.0,
            light: 0.0,
            blood_count_multiplier: 1.0,
            gore_particles: 0,
            ragdoll_fx: 0,
            friendly_fire: false,
            physics_impulse_coeff: 0.0,
            lifetime_add: 0,
            sprite: String::new(),
            extra_entities: String::new(),
            game_effect_entities: String::new(),
            sound_loop_tag: String::new(),
            projectile_file: String::new(),
        }
    }
}

macro_rules! decode_gun_action_fields {
    ($action:ident, $arguments:ident, $defaults:ident; $(
        $index:literal => $field:ident : $decoder:ident
    ),+ $(,)?) => {
        $(
            $action.$field = $arguments.$decoder(
                $index,
                stringify!($field),
                &$defaults.$field,
            )?;
        )+
    };
}

impl ShotState {
    /// Decode one `ConfigGunActionInfo_PassToGame()` call.
    ///
    /// The positional mapping is kept next to the conversion in
    /// `decode_gun_action_fields!`. `nil` means that the Lua script did not set
    /// a value (or removed one by assigning `nil` to its table field), so the
    /// corresponding `ConfigGunActionInfo_Init()` value is used.
    pub(crate) fn from_lua_values(values: &[Value]) -> Result<Self, LuaDecodeError> {
        if values.len() != SHOT_STATE_ARGUMENT_COUNT {
            return Err(LuaDecodeError::WrongArgumentCount {
                expected: SHOT_STATE_ARGUMENT_COUNT,
                actual: values.len(),
            }
            .into());
        }

        let arguments = LuaArguments { values };
        let defaults = Self::default();
        let mut action = Self::default();

        decode_gun_action_fields!(
            action, arguments, defaults;
            // Identity and presentation.
            0 => action_id: string,
            1 => action_name: string,
            2 => action_description: string,
            3 => action_sprite_filename: string,
            4 => action_unidentified_sprite_filename: string,
            5 => action_type: integer,
            // Spawn metadata and unlock flags.
            6 => action_spawn_level: string,
            7 => action_spawn_probability: string,
            8 => action_spawn_requires_flag: string,
            9 => action_spawn_manual_unlock: boolean,
            10 => action_max_uses: integer,
            11 => custom_xml_file: string,
            12 => action_mana_drain: float,
            13 => action_is_dangerous_blast: boolean,
            14 => action_draw_many_count: integer,
            15 => action_ai_never_uses: boolean,
            16 => action_never_unlimited: boolean,
            // State of the card and the current shot.
            17 => state_shuffled: boolean,
            18 => state_cards_drawn: integer,
            19 => state_discarded_action: boolean,
            20 => state_destroyed_action: boolean,
            // Shot timing, trajectory and damage modifiers.
            21 => fire_rate_wait: integer,
            22 => speed_multiplier: float,
            23 => child_speed_multiplier: float,
            24 => dampening: float,
            25 => explosion_radius: float,
            26 => spread_degrees: float,
            27 => pattern_degrees: float,
            28 => screenshake: float,
            29 => recoil: float,
            30 => damage_melee_add: float,
            31 => damage_projectile_add: float,
            32 => damage_electricity_add: float,
            33 => damage_fire_add: float,
            34 => damage_explosion_add: float,
            35 => damage_ice_add: float,
            36 => damage_slice_add: float,
            37 => damage_healing_add: float,
            38 => damage_curse_add: float,
            39 => damage_drill_add: float,
            40 => damage_null_all: float,
            41 => damage_critical_chance: integer,
            42 => damage_critical_multiplier: float,
            43 => explosion_damage_to_materials: float,
            44 => knockback_force: float,
            45 => reload_time: integer,
            46 => lightning_count: integer,
            // Materials and projectile setup.
            47 => material: string,
            48 => material_amount: integer,
            49 => trail_material: string,
            50 => trail_material_amount: integer,
            51 => bounces: integer,
            52 => gravity: float,
            53 => light: float,
            54 => blood_count_multiplier: float,
            55 => gore_particles: integer,
            56 => ragdoll_fx: integer,
            57 => friendly_fire: boolean,
            58 => physics_impulse_coeff: float,
            59 => lifetime_add: integer,
            60 => sprite: string,
            61 => extra_entities: string,
            62 => game_effect_entities: string,
            63 => sound_loop_tag: string,
            64 => projectile_file: string,
        );

        Ok(action)
    }
}

impl FromLuaMulti for ShotState {
    fn from_lua_multi(
        mut values: mlua::prelude::LuaMultiValue,
        _lua: &mlua::prelude::Lua,
    ) -> mlua::prelude::LuaResult<Self> {
        let result = Self::from_lua_values(values.make_contiguous());
        result.map_err(|e| mlua::Error::external(e))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use mlua::{Lua, Variadic};

    use super::*;

    const GENERATED_GUN_ACTION_LUA: &str =
        include_str!("../../../resources/data/scripts/gun/gunaction_generated.lua");

    type CapturedArguments = Rc<RefCell<Option<Vec<Value>>>>;

    fn capture_generated_arguments(lua: &Lua) -> CapturedArguments {
        lua.load(GENERATED_GUN_ACTION_LUA).exec().unwrap();

        let captured = Rc::new(RefCell::new(None));
        let captured_by_hook = Rc::clone(&captured);
        let register = lua
            .create_function(move |_, arguments: Variadic<Value>| {
                *captured_by_hook.borrow_mut() = Some(arguments.into());
                Ok(())
            })
            .unwrap();
        lua.globals().set("RegisterGunAction", register).unwrap();

        captured
    }

    fn pass_to_game(lua: &Lua, setup: &str) -> Result<ShotState, LuaDecodeError> {
        let captured = capture_generated_arguments(lua);
        let script = format!(
            r#"
                local state = {{}}
                ConfigGunActionInfo_Init(state)
                {setup}
                ConfigGunActionInfo_PassToGame(state)
            "#
        );
        lua.load(script).exec().unwrap();

        let values = captured
            .borrow_mut()
            .take()
            .expect("generated Lua function did not call RegisterGunAction");
        ShotState::from_lua_values(&values)
    }

    #[test]
    fn config_init_defaults_match_gun_action_default() {
        let lua = Lua::new();

        assert_eq!(pass_to_game(&lua, "").unwrap(), ShotState::default());
    }

    #[test]
    fn every_generated_argument_maps_to_its_own_field() {
        let lua = Lua::new();
        let action = pass_to_game(
            &lua,
            r#"
                state.action_id = "id-0"
                state.action_name = "name-1"
                state.action_description = "description-2"
                state.action_sprite_filename = "icon-3.png"
                state.action_unidentified_sprite_filename = "unknown-4.png"
                state.action_type = 3
                state.action_spawn_level = "0,1,2"
                state.action_spawn_probability = "0.25,0.5,1"
                state.action_spawn_requires_flag = "TEST_FLAG"
                state.action_spawn_manual_unlock = true
                state.action_max_uses = 37
                state.custom_xml_file = "custom.xml"
                state.action_mana_drain = 100.25
                state.action_is_dangerous_blast = false
                state.action_draw_many_count = 4
                state.action_ai_never_uses = true
                state.action_never_unlimited = false
                state.state_shuffled = true
                state.state_cards_drawn = 9
                state.state_discarded_action = false
                state.state_destroyed_action = true
                state.fire_rate_wait = 73
                state.speed_multiplier = 101.25
                state.child_speed_multiplier = 102.25
                state.dampening = 103.25
                state.explosion_radius = 104.25
                state.spread_degrees = 105.25
                state.pattern_degrees = 106.25
                state.screenshake = 107.25
                state.recoil = 108.25
                state.damage_melee_add = 109.25
                state.damage_projectile_add = 110.25
                state.damage_electricity_add = 111.25
                state.damage_fire_add = 112.25
                state.damage_explosion_add = 113.25
                state.damage_ice_add = 114.25
                state.damage_slice_add = 115.25
                state.damage_healing_add = 116.25
                state.damage_curse_add = 117.25
                state.damage_drill_add = 118.25
                state.damage_null_all = 119.25
                state.damage_critical_chance = 23
                state.damage_critical_multiplier = 120.25
                state.explosion_damage_to_materials = 121.25
                state.knockback_force = 122.25
                state.reload_time = 47
                state.lightning_count = 6
                state.material = "water"
                state.material_amount = 88
                state.trail_material = "oil"
                state.trail_material_amount = 99
                state.bounces = 7
                state.gravity = 123.25
                state.light = 124.25
                state.blood_count_multiplier = 125.25
                state.gore_particles = 12
                state.ragdoll_fx = 2
                state.friendly_fire = true
                state.physics_impulse_coeff = 126.25
                state.lifetime_add = 123
                state.sprite = "projectile.png"
                state.extra_entities = "extra-a.xml,extra-b.xml"
                state.game_effect_entities = "effect.xml"
                state.sound_loop_tag = "loop-tag"
                state.projectile_file = "projectile.xml"
            "#,
        )
        .unwrap();

        assert_eq!(action.action_id, "id-0");
        assert_eq!(action.action_name, "name-1");
        assert_eq!(action.action_description, "description-2");
        assert_eq!(action.action_sprite_filename, "icon-3.png");
        assert_eq!(action.action_unidentified_sprite_filename, "unknown-4.png");
        assert_eq!(action.action_type, 3);
        assert_eq!(action.action_spawn_level, "0,1,2");
        assert_eq!(action.action_spawn_probability, "0.25,0.5,1");
        assert_eq!(action.action_spawn_requires_flag, "TEST_FLAG");
        assert!(action.action_spawn_manual_unlock);
        assert_eq!(action.action_max_uses, 37);
        assert_eq!(action.custom_xml_file, "custom.xml");
        assert_eq!(action.action_mana_drain, 100.25);
        assert!(!action.action_is_dangerous_blast);
        assert_eq!(action.action_draw_many_count, 4);
        assert!(action.action_ai_never_uses);
        assert!(!action.action_never_unlimited);
        assert!(action.state_shuffled);
        assert_eq!(action.state_cards_drawn, 9);
        assert!(!action.state_discarded_action);
        assert!(action.state_destroyed_action);
        assert_eq!(action.fire_rate_wait, 73);
        assert_eq!(action.speed_multiplier, 101.25);
        assert_eq!(action.child_speed_multiplier, 102.25);
        assert_eq!(action.dampening, 103.25);
        assert_eq!(action.explosion_radius, 104.25);
        assert_eq!(action.spread_degrees, 105.25);
        assert_eq!(action.pattern_degrees, 106.25);
        assert_eq!(action.screenshake, 107.25);
        assert_eq!(action.recoil, 108.25);
        assert_eq!(action.damage_melee_add, 109.25);
        assert_eq!(action.damage_projectile_add, 110.25);
        assert_eq!(action.damage_electricity_add, 111.25);
        assert_eq!(action.damage_fire_add, 112.25);
        assert_eq!(action.damage_explosion_add, 113.25);
        assert_eq!(action.damage_ice_add, 114.25);
        assert_eq!(action.damage_slice_add, 115.25);
        assert_eq!(action.damage_healing_add, 116.25);
        assert_eq!(action.damage_curse_add, 117.25);
        assert_eq!(action.damage_drill_add, 118.25);
        assert_eq!(action.damage_null_all, 119.25);
        assert_eq!(action.damage_critical_chance, 23);
        assert_eq!(action.damage_critical_multiplier, 120.25);
        assert_eq!(action.explosion_damage_to_materials, 121.25);
        assert_eq!(action.knockback_force, 122.25);
        assert_eq!(action.reload_time, 47);
        assert_eq!(action.lightning_count, 6);
        assert_eq!(action.material, "water");
        assert_eq!(action.material_amount, 88);
        assert_eq!(action.trail_material, "oil");
        assert_eq!(action.trail_material_amount, 99);
        assert_eq!(action.bounces, 7);
        assert_eq!(action.gravity, 123.25);
        assert_eq!(action.light, 124.25);
        assert_eq!(action.blood_count_multiplier, 125.25);
        assert_eq!(action.gore_particles, 12);
        assert_eq!(action.ragdoll_fx, 2);
        assert!(action.friendly_fire);
        assert_eq!(action.physics_impulse_coeff, 126.25);
        assert_eq!(action.lifetime_add, 123);
        assert_eq!(action.sprite, "projectile.png");
        assert_eq!(action.extra_entities, "extra-a.xml,extra-b.xml");
        assert_eq!(action.game_effect_entities, "effect.xml");
        assert_eq!(action.sound_loop_tag, "loop-tag");
        assert_eq!(action.projectile_file, "projectile.xml");
    }
}
