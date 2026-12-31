//! Emulate the ECS of the game engine.
//!
//! Provides implementation for `GetUpdatedEntityID()` etc.
//!
//! We only emulates one entity, and that is the entity being currently updated
//! (i.e. Mina) returned by `GetUpdatedEntityID()`.
//!
//! For our emulator, we only care for the following components, which are
//! always enabled:
//!  - `DamageModelComponent`: for Blood Magic and Blood to Power, contains `hp`;
//!  - `WalletComponent`: for Gold to Power, contains `money` and `money_spent`.
//!
//! These components are also used by actions, but are not emulated, and returns
//! nil:
//!  - `Inventory2Component` and `ItemActionComponent`: used by Zeta to fire
//! all projectiles;
//!  - `AbilityComponent`, `InventoryGuiComponent` and
//! `PlatformShooterPlayerComponent`: used by Cessation.
//!
//! TODO: Cessation has `find_the_wand_held` function call, which in turn calls
//! `EntityGetAllChildren`, do we need to actually implement this?

use std::sync::Arc;

use mlua::{Function, Lua, MultiValue, Table};

use crate::lua_vm::injection::PreloadPatcher;

type EntityId = i64;
type ComponentId = i64;

const UPDATED_ENTITY_ID: EntityId = 19260817;
const WALLET_COMPONENT_ID: ComponentId = 1000000007;
const DAMAGE_MODEL_COMPONENT_ID: ComponentId = 998244353;

#[derive(Debug)]
struct WalletComponent {
    pub money: f64,
    pub money_spent: f64,
}

impl WalletComponent {
    pub fn set(&mut self, name: &str, v: f64) {
        match name {
            "money" => {
                log::info!("WalletComponent: money set to {}", v);
                self.money = v
            }
            "money_spent" => {
                log::info!("WalletComponent: money_spent set to {}", v);
                self.money_spent = v
            }
            _ => log::warn!(
                "WalletComponent: attempting to set invalid property {} to {}",
                name,
                v
            ),
        }
    }

    pub fn get(&self, name: &str) -> Option<f64> {
        match name {
            "money" => Some(self.money),
            "money_spent" => Some(self.money_spent),
            _ => {
                log::warn!(
                    "WalletComponent: attempting to get invalid property {}",
                    name
                );
                None
            }
        }
    }
}

#[derive(Debug)]
struct DamageModelComponent {
    pub hp: f64,
}

impl DamageModelComponent {
    pub fn set(&mut self, name: &str, v: f64) {
        match name {
            "hp" => {
                log::info!("DamageModelComponent: hp set to {}", v);
                self.hp = v
            }
            _ => log::warn!(
                "DamageModelComponent: attempting to set invalid property {} to {}",
                name,
                v
            ),
        }
    }

    pub fn get(&self, name: &str) -> Option<f64> {
        match name {
            "hp" => Some(self.hp),
            _ => {
                log::warn!(
                    "DamageModelComponent: attempting to get invalid property {}",
                    name
                );
                None
            }
        }
    }
}

#[derive(Debug)]
pub struct EcsEmulationConfig {
    pub initial_hp: f64,
    pub initial_money: f64,
}

impl Default for EcsEmulationConfig {
    fn default() -> Self {
        Self {
            initial_hp: 1e9,
            initial_money: 1e9,
        }
    }
}

#[derive(Debug)]
struct EmulatedEcsInner {
    pub wallet_component: WalletComponent,
    pub damage_model_component: DamageModelComponent,
}

impl EmulatedEcsInner {
    pub fn new(config: &EcsEmulationConfig) -> Self {
        Self {
            wallet_component: WalletComponent {
                money: config.initial_money,
                money_spent: 0.0,
            },
            damage_model_component: DamageModelComponent {
                hp: config.initial_hp,
            },
        }
    }

    fn entity_get_first_component(
        _: &Lua,
        (eid, name): (EntityId, String),
    ) -> mlua::Result<Option<ComponentId>> {
        if eid != UPDATED_ENTITY_ID {
            log::warn!("attempting to query invalid entity {}", eid);
            return Ok(None);
        }

        match name.as_str() {
            "WalletComponent" => Ok(Some(WALLET_COMPONENT_ID)),
            "DamageModelComponent" => Ok(Some(DAMAGE_MODEL_COMPONENT_ID)),
            _ => {
                log::warn!("attempting to get invalid component {}", name);
                Ok(None)
            }
        }
    }

    fn entity_get_component(
        lua: &Lua,
        (eid, name): (EntityId, String),
    ) -> mlua::Result<Option<Vec<ComponentId>>> {
        Self::entity_get_first_component(lua, (eid, name)).map(|cid| cid.map(|cid| [cid].into()))
    }

    fn component_get_value_2(
        &self,
        _: &Lua,
        (cid, name): (ComponentId, String),
    ) -> mlua::Result<Option<f64>> {
        Ok(match cid {
            WALLET_COMPONENT_ID => self.wallet_component.get(&name),
            DAMAGE_MODEL_COMPONENT_ID => self.damage_model_component.get(&name),
            _ => {
                log::warn!("Attempting to access invalid component {}", cid);
                None
            }
        })
    }

    fn component_get_value_float(
        &self,
        lua: &Lua,
        (cid, name): (ComponentId, String),
    ) -> mlua::Result<mlua::Value> {
        self.component_get_value_2(lua, (cid, name))
            .map(|ret| match ret {
                Some(v) => mlua::Value::Number(v),
                None => mlua::Value::Nil,
            })
    }

    fn component_set_value_2(
        &self,
        _: &Lua,
        (cid, name, v): (ComponentId, String, mlua::MultiValue),
    ) -> mlua::Result<()> {
        // We don't actually set any value for now. Logging is sufficent.
        log::info!(
            "attempting to set {} to {:?} for component {}",
            name,
            v,
            cid
        );
        Ok(())
    }

    fn entity_inflict_damage(
        &self,
        _: &Lua,
        (eid, amount, damage_type, _args): (i64, f64, String, MultiValue),
    ) -> mlua::Result<()> {
        // Again, no actual damage is inflicted
        log::info!(
            "attempting to inflict {} ({}) damage to {}",
            amount,
            damage_type,
            eid
        );
        Ok(())
    }
}

pub struct EmulatedEcsHooks {
    inner: Arc<EmulatedEcsInner>,
    funcs: Vec<(&'static str, Function)>,
}

impl EmulatedEcsHooks {
    pub fn try_new(lua: &Lua, config: &EcsEmulationConfig) -> Result<Self, anyhow::Error> {
        let inner: Arc<EmulatedEcsInner> = EmulatedEcsInner::new(config).into();

        let inner_moved = inner.clone();
        let component_get_value_2 = move |lua: &Lua, (cid, name): (ComponentId, String)| {
            inner_moved.component_get_value_2(lua, (cid, name))
        };

        let inner_moved = inner.clone();
        let component_set_value_2 =
            move |lua: &Lua, (cid, name, v): (ComponentId, String, mlua::MultiValue)| {
                inner_moved.component_set_value_2(lua, (cid, name, v))
            };

        let inner_moved = inner.clone();
        let entity_inflict_damage =
            move |lua: &Lua, (eid, amount, damage_type, args): (i64, f64, String, MultiValue)| {
                inner_moved.entity_inflict_damage(lua, (eid, amount, damage_type, args))
            };

        let funcs = vec![
            (
                "GetUpdatedEntityID",
                lua.create_function(Self::get_updated_entity_id)?,
            ),
            (
                "EntityGetFirstComponent",
                lua.create_function(EmulatedEcsInner::entity_get_first_component)?,
            ),
            (
                "EntityGetFirstComponentIncludingDisabled",
                lua.create_function(EmulatedEcsInner::entity_get_first_component)?,
            ),
            (
                "EntityGetComponent",
                lua.create_function(EmulatedEcsInner::entity_get_component)?,
            ),
            (
                "ComponentSetValue2",
                lua.create_function(component_set_value_2)?,
            ),
            (
                "ComponentGetValue2",
                lua.create_function(component_get_value_2)?,
            ),
            (
                "EntityInflictDamage",
                lua.create_function(entity_inflict_damage)?,
            ),
        ];

        Ok(Self { inner, funcs })
    }

    fn get_updated_entity_id(_: &Lua, _: ()) -> mlua::Result<i64> {
        log::trace!("fetching updated entity id");
        Ok(UPDATED_ENTITY_ID)
    }
}

impl PreloadPatcher for EmulatedEcsHooks {
    fn patch(&self, ctx: &Table) -> Result<(), anyhow::Error> {
        for (name, func) in &self.funcs {
            ctx.set(*name, func)?;
        }
        Ok(())
    }
}
