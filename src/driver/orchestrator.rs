//! Orchestrator for all jobs.

use std::{borrow::Cow, cell::OnceCell, path::{Path, PathBuf}};

use anyhow::Context;

use crate::{driver::{damage_report::DamageReport, wand_generator::{self, Spell, WandGenerator}}, lua_vm::{LuaVM, PatcherConfig, tracker::Tracker}, solver::projectile_lib::ProjectileLibrary, utils::call_graph::stack_frames::ProjectileStackFrame};

pub struct Orchestrator {
    resource_root: PathBuf,
    vm: LuaVM,
    projectile_lib: OnceCell<ProjectileLibrary>
}

/// Token indicating that a wand has been created.
pub struct OrchestratorWandToken<'a> {
    orchestrator: &'a Orchestrator
}

/// Token indicating that evaluation of a wand has been completed.
pub struct OrchestratorEvalToken<'a> {
    remaining_mana: i64,
    orchestrator: &'a Orchestrator
}

impl Orchestrator {

    fn validate_resource_root(resources: &Path) -> anyhow::Result<()> {
        let gun_script = resources
            .join("data")
            .join("scripts")
            .join("gun")
            .join("gun.lua");

        if !resources.is_dir() {
            anyhow::bail!(
                "resource root `{}` does not exist or is not a directory. expected a resource root containing `data/`",
                resources.display()
            );
        }
        if !gun_script.is_file() {
            anyhow::bail!(
                "required gun script `{}` was not found under resource root `{}`. the resource root must contain `data/`",
                gun_script.display(),
                resources.display()
            );
        }

        Ok(())
    }

    /// Falliable method to create a new orchestrator.
    pub fn try_new(
        resource_root: &Path,
        patcher_config: &PatcherConfig
    ) -> Result<Self, anyhow::Error> {
        Self::validate_resource_root(resource_root)?;
        
        let vm = LuaVM::try_new_with_config(resource_root, patcher_config).with_context(
            || {
                format!(
                    "failed to initialize the Lua VM from resource root `{}`",
                    resource_root.to_string_lossy()
                )
            },
        )?;

        Ok(Self { resource_root: PathBuf::from(resource_root), vm, projectile_lib: OnceCell::new() })
    }

    /// Set the wand to use some spells.
    pub fn set_wand(
        &'_ self,
        spells: impl Iterator<Item = Cow<'static, str>>
    ) -> Result<OrchestratorWandToken<'_>, anyhow::Error> {
        self.vm.reset_for_next_wand()?;

        let spells = spells.map(|s| Spell::new(s));
        let wand_generator = WandGenerator::new()
            .with_spells(spells);
        wand_generator.validate_actions(self.vm.get_vm())
            .context("invalid deck")?;
        wand_generator.build_chunk(self.vm.get_vm()).exec()
            .context("failed to build wand script")?;

        Ok(OrchestratorWandToken{ orchestrator: self })
    }

    /// Load projectile library from the resource root.
    /// 
    /// This will be done automatically if projectile library is needed. You can
    /// manually load the projectile library using this method.
    pub fn load_projectile_library(&self) -> Result<(), anyhow::Error> {
        if self.projectile_lib.get().is_none() {
            anyhow::bail!("projectile lib has already been loaded");
        } else {
            let projectile_lib = ProjectileLibrary::parse(&self.resource_root)?;
            self.projectile_lib.set(projectile_lib).unwrap();
            Ok(())
        }
    }

    /// Get the underlying Lua virtual machine.
    /// 
    /// You can get the tracker here, but it is preferable to use
    /// [`OrchestratorEvalToken`] instead.
    pub fn get_vm(&self) -> &LuaVM { &self.vm }

    /// Get the projectile library.
    /// 
    /// May panic if the projectile library is not loaded, and the loading
    /// subroutine panicks.
    pub fn get_projectile_lib(&self) -> &ProjectileLibrary {
        if self.projectile_lib.get().is_none() {
            self.load_projectile_library().expect("failed to create projectile library");
        }
        self.projectile_lib.get().unwrap()
    }
}

impl<'a> OrchestratorWandToken<'a> {
    pub fn evaluate(
        self,
        starting_mana: i64
    ) -> Result<OrchestratorEvalToken<'a>, anyhow::Error> {
        let shot_script = format!(
            "_start_shot({:?})\n_draw_actions_for_shot(true)\n",
            starting_mana
        );
        let vm = self.orchestrator.vm.get_vm();
        vm.load(shot_script)
            .exec()
            .context("failed to execute the shot")?;
        let remaining_mana = vm
            .globals()
            .get::<i64>("mana")
            .context("failed to read `mana` after executing the shot")?;

        Ok(OrchestratorEvalToken { remaining_mana, orchestrator: &self.orchestrator })
    }
}

impl<'a> OrchestratorEvalToken<'a> {
    pub fn get_remaining_mana(&self) -> i64 {
        self.remaining_mana
    }

    pub fn get_tracker(&self) -> &Tracker {
        self.orchestrator.vm.get_tracker()
    }

    pub fn count_projectile_spawns(&self) -> usize {
        let tree = self.get_tracker().get_projectile_stack_tracker().get_call_tree();
        let mut count = 0;
        tree.depth_first_traversal_mut(|frame, _| {
            if matches!(frame, ProjectileStackFrame::ProjectileSpawn(_)) {
                count += 1;
            }
        });
        count
    }

    pub fn generate_damage_report(&self) -> Result<DamageReport, anyhow::Error> {
        DamageReport::try_new(
            self.orchestrator.get_projectile_lib(),
            &self.get_tracker().get_projectile_stack_tracker().get_call_tree()
        )
    }
}

