//! Implementation of PRNG in the Lua script.
//! 
//! Re-implementation of https://github.com/pudy248/noitaWandAtlas/blob/main/src/noita_random.h
//! 
//! See also https://noita.wiki.gg/wiki/Technical:_Noita_PRNG

use std::{cell::RefCell, rc::Rc};

use mlua::{Function, Lua};

use crate::lua_vm::injection::PreloadPatcher;

#[derive(Debug, Clone, Default)]
pub struct PrngConfig {
    world_seed: u32,
    frame_num: u32
}

#[derive(Debug, Clone)]
struct NollaPrngInner {
    world_seed: u32,
    seed: i32
}

impl NollaPrngInner {
    pub fn new(world_seed: u32) -> Self {
        NollaPrngInner { world_seed, seed: world_seed as i32 }
    }

    fn set_random_seed_helper(r: f64) -> u64 {
        let e = r.to_bits() & 0x7fffffffffffffff;
        let c = if r < 0.0 { -1i64 } else { 1 };

        let f = (e & 0xfffffffffffff) | 0x0010000000000000;
        let g = 0x433 - (e >> 0x34);
        let h = f >> (g as i32);


        let j = !(if 0x433 < (((e >> 0x20) & 0xffffffff) >> 0x14) {1u32} else {0u32}) + 1;
        let a = (j as u64) << 0x20 | (j as u64);
        let b = ((!a & h) | (f << 0xd & a)) as i64 * c;
        (b & 0xffffffff) as u64
    }

    fn set_random_seed_helper_2(a: u32, b: u32, ws: u64) -> u32 {
        let u2 = ((a - b) as u64 - ws ^ ws >> 0xd) as u32;
        let u1 = ((b - u2) as u64 - ws ^ (u2 as u64) << 8) as u32;
        let u3 = ((ws - u2 as u64) - (u1 ^ u1) as u64 >> 0xd) as u32;
        let u2 = ((u2 - u1) - u3 ^ u3 >> 0xc) as u32;
        let u1 = ((u1 - u2) - u3 ^ u2 << 0x10) as u32;
        let u3 = ((u3 - u2) - u1 ^ u1 >> 5) as u32;
        let u2 = ((u2 - u1) - u3 ^ u3 >> 3) as u32;
        let u1 = ((u1 - u2) - u3 ^ u2 << 10) as u32;

        (u3 - u2) - u1 ^ u1 >> 0xf
    }

    pub fn set_random_seed(&mut self, x: f64, y: f64) {
        let ws = self.world_seed as u32;
        let a = ws ^ 0x93262e6f;
        let b = a & 0xfff;
        let c = (a >> 0xc) & 0xfff;

        let x_ = x + b as f64;
        let mut y_ = y + c as f64;

        let mut r = x_ * 134217727.0;
        let e = Self::set_random_seed_helper(r);

        let x__ = x_.to_bits() & 0x7fffffffffffffff;
        let y__ = y_.to_bits() & 0x7fffffffffffffff;

        if (102400.0 <= f64::from_bits(y__)) | (f64::from_bits(x__) <= 1.0) {
            r = y_ * 134217727.0;
        } else {
            let mut y___ = y_ * 3483.328;
            let t = f64::from_bits(e);
            y___ += t;
            y_ *= y___;
            r = y_;
        }

        let f = Self::set_random_seed_helper(r);
        let g = Self::set_random_seed_helper_2(e as u32, f as u32, ws as u64);
        
        let s = g as f64 / 4294967295.0 * 2147483639.0 + 1.0;
        self.seed = s as i32;

        self.next();

        let mut h = ws & 3;
        while h > 0 {
            self.next();
            h -= 1
        }
    }

    pub fn next(&mut self) -> f32 {
        let v4 = self.seed * 0x41a7 + (self.seed / 0x1f31d) * -0x7fffffff;
        let v4 = if v4 < 0 { v4 + 0x7fffffff } else {v4};
        self.seed = v4;
        return (v4 as f32) / (0x7fffffff as f32);
    }

    /// Lua entry point `Random()`
    pub fn random(&mut self, a: Option<i32>, b: Option<i32>) -> i32 {
        let (a, b) = if b.is_none() {
            if a.is_none() {
                (0, 1)
            } else {
                (0, a.unwrap())
            }
        } else {
            (a.unwrap(), b.unwrap())
        };

        let v4 = self.seed * 0x41a7 + (self.seed / 0x1f31d) * -0x7fffffff;
        let v4 = if v4 < 0 { v4 + 0x7fffffff } else { v4 };
        self.seed = v4;

        a + ((((b - a + 1) as f64) * (v4 as f64) * 4.656612875e-10)) as i32
    }
}

pub struct PrngPatcher {
    inner: Rc<RefCell<NollaPrngInner>>,
    funcs: Vec<(&'static str, Function)>,
}

impl PrngPatcher {
    pub fn try_new(lua: &Lua, config: &PrngConfig) -> Result<Self, anyhow::Error> {

        let inner: Rc<_> = RefCell::new(NollaPrngInner::new(config.world_seed)).into();

        let inner_moved = inner.clone();
        let set_random_seed = lua.create_function(
            move |_: &Lua, (a, b): (f64, f64)| {
                Ok(inner_moved.borrow_mut().set_random_seed(a, b))
            }
        )?;

        let inner_moved = inner.clone();
        let random = lua.create_function(
            move |_: &Lua, (a, b): (Option<i32>, Option<i32>)| {
                Ok(inner_moved.borrow_mut().random(a, b))
            }
        )?;

        let frame_num = config.frame_num;
        let game_get_frame_num = lua.create_function(move |_: &Lua, _: ()| Ok(frame_num))?;

        let funcs = vec![
            ("GameGetFrameNum", game_get_frame_num),
            ("SetRandomSeed", set_random_seed),
            ("Random", random)
        ];

        Ok(Self {
            inner,
            funcs
        })
    }
}

impl PreloadPatcher for PrngPatcher {
    fn patch(&self, ctx: &mlua::prelude::LuaTable) -> Result<(), anyhow::Error> {
        for (name, func) in &self.funcs {
            ctx.set(*name, func)?;
        }
        Ok(())
    }
}
