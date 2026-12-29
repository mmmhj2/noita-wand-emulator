//! Library for definition of all projectiles

use std::{collections::HashMap, default, ffi::OsStr, fs, path::{Path, PathBuf}};

use roxmltree::Node;
use walkdir::FileType;

use crate::solver::damages::{BaseDamage, DamageTypes::{self, Projectile}, ExplosionDamage, VelocityDependentDamage};

struct ProjectileLibraryInner {
    pub library: HashMap<String, BaseDamage>
}

impl ProjectileLibraryInner {

    fn collect_xml_files(root_dir: &Path) -> Result<Vec<PathBuf>, anyhow::Error> {
        let xml_extension = OsStr::new("xml");

        let files: Vec<_> = walkdir::WalkDir::new(root_dir)
            .follow_links(false)        // We don't want symlink shenanigans
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?;
        let xml_files: Vec<_> = files.into_iter()
            .filter(|p| (p.file_type().is_file()))
            .filter(|p| p.path().extension() == Some(xml_extension))
            .map(|p| p.into_path())
            .collect();
        Ok(xml_files)
    }

    fn parse_projectile_component(projectile_component: &Node) -> Result<BaseDamage, anyhow::Error> {
        
        let mut damage_by_types = HashMap::new();

        let mut has_velocity_dependent_damage = false;
        let mut velocity: VelocityDependentDamage  = Default::default();

        for attribute in projectile_component.attributes() {
            match attribute.name() {
                "damage" => {
                    damage_by_types.insert(Projectile, attribute.value().parse::<>()?);
                },
                // Velocity dependent damages
                "damage_scaled_by_speed" => {
                    // TODO: check this truthy condition
                    has_velocity_dependent_damage = matches!(attribute.value(), "true" | "True" | "1");
                },
                "speed_min" => {
                    velocity.initial_speed_min = attribute.value().parse::<>()?
                },
                "speed_max" => {
                    velocity.initial_speed_max = attribute.value().parse::<>()?
                },
                "die_on_low_velocity_limit" => {
                    velocity.die_on_low_velocity_limit = attribute.value().parse::<>()?
                },
                "die_on_low_velocity" => {
                    velocity.die_on_low_velocity = matches!(attribute.value(), "true" | "True" | "1");
                },
                "damage_scale_max_speed" => {
                    velocity.damage_scale_max_speed = attribute.value().parse::<>()?
                },
                "damage_scaled_by_speed" => {
                    has_velocity_dependent_damage = matches!(attribute.value(), "true" | "True" | "1");
                },
                _ => {}
            }
        }

        let damage_by_type_config = projectile_component
            .descendants()
            .find(|n| n.has_tag_name("damage_by_type"));
        if let Some(damage_by_type_config) = damage_by_type_config {
            // FIXME: Seems to be a quadratic complexity degration.
            for attribute in damage_by_type_config.attributes() {
                let damage_type = DamageTypes::try_from(attribute.name())?;

                if matches!(damage_type, DamageTypes::Projectile) {
                    log::warn!("projectile-typed damage ignored in damage_by_type config.")
                } else {
                    damage_by_types.insert(damage_type, attribute.value().parse::<>()?);
                }
            }
        }

        // Warn on ConfigDamageCritical
        projectile_component
            .descendants()
            .find(|n| n.has_tag_name("config_damage_critical"))
            .map(|_| {
                log::warn!("ignored `config_damage_critical` in `ProjectileComponent`");
                Some(())
            });

        let mut has_explosion = false;
        let mut explosion: ExplosionDamage = Default::default();
        let explosion_config = projectile_component
            .descendants()
            .find(|n| n.has_tag_name("config_explosion"));
        if let Some(explosion_config) = explosion_config {
            has_explosion = true;
            for attribute in explosion_config.attributes() {
                match attribute.name() {
                    "damage" => {
                        explosion.damage = attribute.value().parse::<>()?;
                    },
                    "explosion_radius" => {
                        explosion.radius = attribute.value().parse::<>()?;
                    }
                    _ => {}
                }
            }

            explosion_config
                .descendants()
                .find(|n| n.has_tag_name("config_damage_critical"))
                .map(|_| {
                    log::warn!("ignored `config_damage_critical` in `config_explosion`");
                    Some(())
                });
        }

        let explosion = has_explosion.then_some(explosion);
        let velocity = has_velocity_dependent_damage.then_some(velocity);

        Ok(BaseDamage { damage_by_types, explosion, critical: None, velocity })
    }

    fn parse_xml_tree(document: &roxmltree::Document) -> Result<BaseDamage, anyhow::Error> {
        let entity = document.descendants()
            .find(|n| n.has_tag_name("Entity"));
        if entity.is_none() {
            log::warn!("Ignored due to missing Entity tag");
            return Err(anyhow::anyhow!("Ignored due to missing Entity tag"));
        }
        let entity = entity.unwrap();

        let projectile_component = entity.descendants()
            .find(|n| n.has_tag_name("ProjectileComponent"));
        if projectile_component.is_none() {
            log::warn!("Ignored due to missing ProjectileComponent tag");
            return Err(anyhow::anyhow!("Ignored due to missing ProjectileComponent tag"));
        }
        let projectile_component = projectile_component.unwrap();

        Self::parse_projectile_component(&projectile_component)
    }

    pub fn parse(root_dir: &Path) -> Result<Self, anyhow::Error> {
        let mut library = HashMap::new();

        let xml_files = Self::collect_xml_files(root_dir)?;

        for file in xml_files {
            let file_str = fs::read_to_string(&file)?;
            log::info!("Parsing {}.", file.to_string_lossy());
            let parsed_result = Self::parse_xml_tree(&roxmltree::Document::parse(&file_str)?);

            match parsed_result {
                Ok(ok) => {
                    // TODO: revisit this splitting method. It is ugly.
                    let file_path_str = file.to_str()
                        .expect("XML file path should be Unicode")
                        .to_string();
                    let data_byte_index = file_path_str.find("data")
                        .expect("all XML files should be int `data` directory");
                    let file_path_str = file_path_str[data_byte_index..].to_string();
                    library.insert(file_path_str, ok);
                },
                Err(err) => {
                    log::warn!("failed to parse {}: {}. this file is ignored", file.to_string_lossy(), err)
                },
            }
        }

        Ok(Self { library })
    }
}

pub struct ProjectileLibrary {
    inner: ProjectileLibraryInner
}

#[cfg(test)]
mod test {
    use std::{fs, path::PathBuf};
    use crate::solver::damages::DamageTypes::{Fire, Slice};

use super::*;

    #[test]
    fn collect_xml() {
        let path = PathBuf::from("./resources/");
        ProjectileLibraryInner::collect_xml_files(&path).unwrap();
    }

    #[test]
    fn parse_xml_bullet_heavy() {
        let path = PathBuf::from("./resources/data/entities/projectiles/deck/bullet_heavy.xml");
        let doc_str = fs::read_to_string(path).unwrap();
        let doc = roxmltree::Document::parse(&doc_str).unwrap();
        let parsed = ProjectileLibraryInner::parse_xml_tree(&doc).unwrap();
        println!("{:#?}", parsed);

        assert_eq!(parsed.damage_by_types[&Projectile], 0.51);
    }

    #[test]
    fn parse_xml_grenade() {
        let path = PathBuf::from("./resources/data/entities/projectiles/deck/grenade.xml");
        let doc_str = fs::read_to_string(path).unwrap();
        let doc = roxmltree::Document::parse(&doc_str).unwrap();
        let parsed = ProjectileLibraryInner::parse_xml_tree(&doc).unwrap();
        println!("{:#?}", parsed);

        assert_eq!(parsed.damage_by_types[&Projectile], 1.3);
        assert_eq!(parsed.damage_by_types[&Fire], 0.5);
    }

    #[test]
    fn parse_xml_arrow() {
        let path = PathBuf::from("./resources/data/entities/projectiles/deck/arrow.xml");
        let doc_str = fs::read_to_string(path).unwrap();
        let doc = roxmltree::Document::parse(&doc_str).unwrap();
        let parsed = ProjectileLibraryInner::parse_xml_tree(&doc).unwrap();
        println!("{:#?}", parsed);

        assert_eq!(parsed.damage_by_types[&Slice], 0.2);
    }

    #[test]
    fn parse_all() {
        let path = PathBuf::from("./resources/");
        
        let parsed = ProjectileLibraryInner::parse(&path).unwrap();

        println!("{:#?}", parsed.library);
    }
}
