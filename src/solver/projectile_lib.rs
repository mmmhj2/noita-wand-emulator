//! Library for definition of all projectiles

use std::{
    cell::OnceCell,
    collections::HashMap,
    ffi::OsStr,
    fs,
    path::{Path, PathBuf},
    rc::Rc,
};

use quick_xml::XmlVersion;
use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;

use crate::solver::{
    damages::DamageTypes,
    projectile_definition::{
        ExplosionConfig, ProjectileComponentDefinition, ProjectileType, VelocityComponent,
        VelocityDependentDamageConfig,
    },
};

/// A single XML element with its attributes and children.
///
/// TODO: This struct exists to mimic `roxmltree` behavior to facilitate
/// migration from `roxmltree` to `quick_xml`. Revisit and refactor after
/// stablization.
#[derive(Debug, Default)]
struct XmlNode {
    name: String,
    attributes: Vec<(String, String)>,
    children: Vec<XmlNode>,
}

impl XmlNode {
    fn from_start(start: &BytesStart<'_>) -> Result<Self, anyhow::Error> {
        let mut attributes = start.attributes();
        // Some definitions has duplicated attributes...
        attributes.with_checks(false);

        let mut parsed_attributes = Vec::new();
        for attribute in attributes {
            let attribute = attribute?;
            let name = attribute.key.as_ref().to_owned();
            let value = attribute
                .normalized_value(XmlVersion::Implicit1_0)?
                .into_owned();
            parsed_attributes.push((name, value));
        }

        Ok(Self {
            name: start.name().as_ref().to_owned(),
            attributes: parsed_attributes,
            children: Vec::new(),
        })
    }

    fn has_tag_name(&self, tag_name: &str) -> bool {
        self.name == tag_name
    }

    fn attributes(&self) -> impl Iterator<Item = (&str, &str)> + '_ {
        self.attributes
            .iter()
            .map(|(name, value)| (name.as_str(), value.as_str()))
    }

    /// Finds the first element with `tag_name` in this subtree, including
    /// `self`, in document order.
    fn find_descendant(&self, tag_name: &str) -> Option<&XmlNode> {
        if self.has_tag_name(tag_name) {
            return Some(self);
        }
        self.children
            .iter()
            .find_map(|child| child.find_descendant(tag_name))
    }
}

/// A parsed XML document kept alive long enough to inspect its elements.
///
/// TODO: This struct exists to mimic `roxmltree` behavior to facilitate
/// migration from `roxmltree` to `quick_xml`. Revisit and refactor after
/// stablization.
struct XmlDocument {
    roots: Vec<XmlNode>,
}

impl XmlDocument {
    fn parse(path: &Path) -> Result<Self, anyhow::Error> {
        let mut reader = Reader::from_file(path)?;
        // Treat `<tag/>` like `<tag></tag>` so the tree builder only needs to
        // handle Start/End pairs.
        reader.config_mut().expand_empty_elements = true;

        let mut buffer: Vec<u8> = Vec::new();
        let mut roots = Vec::new();
        let mut stack: Vec<XmlNode> = Vec::new();

        loop {
            match reader.read_event_into(&mut buffer)? {
                Event::Start(start) => {
                    stack.push(XmlNode::from_start(&start)?);
                }
                Event::Empty(empty) => {
                    let node = XmlNode::from_start(&empty)?;
                    match stack.last_mut() {
                        Some(parent) => parent.children.push(node),
                        None => roots.push(node),
                    }
                }
                Event::End(_) => {
                    let Some(node) = stack.pop() else {
                        return Err(anyhow::anyhow!("unexpected closing tag in XML document"));
                    };
                    match stack.last_mut() {
                        Some(parent) => parent.children.push(node),
                        None => roots.push(node),
                    }
                }
                Event::Eof => break,
                _ => {}
            }
        }

        if !stack.is_empty() {
            return Err(anyhow::anyhow!("unclosed elements in XML document"));
        }

        Ok(Self { roots })
    }

    /// Finds the first element with `tag_name` in document order.
    fn find_descendant(&self, tag_name: &str) -> Option<&XmlNode> {
        self.roots
            .iter()
            .find_map(|root| root.find_descendant(tag_name))
    }
}

#[derive(Debug)]
struct ProjectileLibraryInner {
    /// TODO: Hashing `PathBuf` seems fragile to me, but that is how the game
    /// identifies projectiles. Maybe find a better way?
    pub library: HashMap<PathBuf, ProjectileComponentDefinition>,
}

impl ProjectileLibraryInner {
    fn collect_xml_files(root_dir: &Path) -> Result<Vec<PathBuf>, anyhow::Error> {
        let xml_extension = OsStr::new("xml");

        let files: Vec<_> = walkdir::WalkDir::new(root_dir)
            .follow_links(false) // We don't want symlink shenanigans
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?;
        let xml_files: Vec<_> = files
            .into_iter()
            .filter(|p| p.file_type().is_file())
            .filter(|p| p.path().extension() == Some(xml_extension))
            .map(|p| p.into_path())
            .collect();
        Ok(xml_files)
    }

    fn parse_projectile_component(
        projectile_component: &XmlNode,
    ) -> Result<ProjectileComponentDefinition, anyhow::Error> {
        let mut projectile_type: OnceCell<ProjectileType> = OnceCell::new();
        let mut damage_by_types = HashMap::new();
        let mut has_velocity_dependent_damage = false;
        let mut velocity: VelocityDependentDamageConfig = Default::default();

        for (name, value) in projectile_component.attributes() {
            match name {
                "damage" => {
                    damage_by_types.insert(DamageTypes::Projectile, value.parse::<f64>()?);
                }
                // Velocity dependent damages
                "damage_scaled_by_speed" => {
                    // TODO: check this truthy condition
                    has_velocity_dependent_damage = matches!(value, "true" | "True" | "1");
                }
                "speed_min" => velocity.initial_speed_min = value.parse::<f64>()?,
                "speed_max" => velocity.initial_speed_max = value.parse::<f64>()?,
                "die_on_low_velocity_limit" => {
                    velocity.die_on_low_velocity_limit = value.parse::<f64>()?
                }
                "die_on_low_velocity" => {
                    velocity.die_on_low_velocity = matches!(value, "true" | "True" | "1");
                }
                "damage_scale_max_speed" => {
                    velocity.damage_scale_max_speed = value.parse::<f64>()?;
                }
                "projectile_type" => {
                    projectile_type
                        .set(ProjectileType::try_from(value)?)
                        .map_err(|_| log::warn!("duplicated projectile_type definition"));
                }
                _ => {}
            }
        }

        let damage_by_type_config = projectile_component.find_descendant("damage_by_type");
        if let Some(damage_by_type_config) = damage_by_type_config {
            // FIXME: Seems to be a quadratic complexity degration.
            for (name, value) in damage_by_type_config.attributes() {
                let damage_type = DamageTypes::try_from(name)?;

                if matches!(damage_type, DamageTypes::Projectile) {
                    log::warn!(
                        "Projectile-typed damage ignored in damage_by_type config. \
                        Only `damage` attribute for `ProjectileComponent` is used."
                    );
                } else if matches!(damage_type, DamageTypes::Explosion) {
                    log::warn!(
                        "Explosion-typed damage ignored in damage_by_type config. \
                        Only `damage` attribute for `config_explosion` is used."
                    );
                } else {
                    damage_by_types.insert(damage_type, value.parse::<f64>()?);
                }
            }
        }

        // Warn on ConfigDamageCritical
        if projectile_component
            .find_descendant("config_damage_critical")
            .is_some()
        {
            log::warn!("ignored `config_damage_critical` in `ProjectileComponent`");
        }

        let mut has_explosion = false;
        let mut explosion: ExplosionConfig = Default::default();
        let explosion_config = projectile_component.find_descendant("config_explosion");
        if let Some(explosion_config) = explosion_config {
            has_explosion = true;
            for (name, value) in explosion_config.attributes() {
                match name {
                    "damage" => {
                        explosion.damage = value.parse::<f64>()?;
                    }
                    "explosion_radius" => {
                        explosion.radius = value.parse::<f64>()?;
                    }
                    _ => {}
                }
            }

            if explosion_config
                .find_descendant("config_damage_critical")
                .is_some()
            {
                log::warn!("ignored `config_damage_critical` in `config_explosion`");
            }
        }

        // Defaults to Projectile types.
        let projectile_type = projectile_type.take().unwrap_or(ProjectileType::Projectile);
        let explosion = has_explosion.then_some(explosion);
        let velocity = has_velocity_dependent_damage.then_some(velocity);

        Ok(ProjectileComponentDefinition {
            projectile_type,
            damage_by_types,
            explosion,
            velocity,
        })
    }

    fn parse_velocity_component(node: &XmlNode) -> Result<VelocityComponent, anyhow::Error> {
        let mut velocity_component: VelocityComponent = Default::default();

        for (name, value) in node.attributes() {
            match name {
                "gravity_x" => velocity_component.gravity_x = value.parse()?,
                "gravity_y" => velocity_component.gravity_y = value.parse()?,
                "air_friction" => velocity_component.friction = value.parse()?,
                "mass" => velocity_component.mass = value.parse()?,
                _ => {}
            }
        }

        Ok(velocity_component)
    }

    fn parse_xml_tree(path: &Path) -> Result<ProjectileComponentDefinition, anyhow::Error> {
        let document = XmlDocument::parse(path)?;

        let Some(entity) = document.find_descendant("Entity") else {
            log::warn!(
                "file {} ignored due to missing Entity tag",
                path.to_string_lossy()
            );
            return Err(anyhow::anyhow!("missing Entity tag"));
        };

        let Some(projectile_component) = entity.find_descendant("ProjectileComponent") else {
            log::warn!(
                "file {} ignored due to missing ProjectileComponent tag",
                path.to_string_lossy()
            );
            return Err(anyhow::anyhow!("missing ProjectileComponent tag"));
        };

        let mut projectile_component = Self::parse_projectile_component(projectile_component)?;

        // Find the velocity component
        if let Some(velocity) = &mut projectile_component.velocity {
            let velocity_component = entity
                .find_descendant("Base")
                .expect("`Base` should always exist")
                .find_descendant("VelocityComponent");

            if let Some(velocity_component) = velocity_component {
                velocity.velocity = Self::parse_velocity_component(velocity_component)?;
            } else {
                log::warn!(
                    "projectile {} has velocity dependeny damage, \
                    but does not have `VelocityComponent`. \
                    VDD estimation may be off.",
                    path.to_string_lossy()
                );
            }
        }

        Ok(projectile_component)
    }

    fn strip_to_data(path: &Path) -> Option<PathBuf> {
        let comps: Vec<_> = path.components().collect();
        let idx = comps.iter().position(|c| c.as_os_str() == "data")?;
        Some(comps[idx..].iter().collect())
    }

    /// Normalize a projectile path relative to the directory being parsed.
    fn normalize_projectile_path(path: &Path, root_dir: &Path) -> Option<PathBuf> {
        if let Ok(relative) = path.strip_prefix(root_dir) {
            if relative
                .components()
                .next()
                .is_some_and(|component| component.as_os_str() == "data")
            {
                return Some(relative.to_path_buf());
            }
            if root_dir.file_name() == Some(OsStr::new("data")) {
                return Some(Path::new("data").join(relative));
            }
            if root_dir.join("data").is_dir() {
                return None;
            }
        }
        Self::strip_to_data(path)
    }

    pub fn parse(root_dir: &Path) -> Result<Self, anyhow::Error> {
        let mut library = HashMap::new();

        let xml_files = Self::collect_xml_files(root_dir)?;

        for file in xml_files {
            log::trace!("parsing projectile file {}.", file.to_string_lossy());
            // A malformed file must not abort loading the whole library.
            let parsed_result = Self::parse_xml_tree(&file);

            match parsed_result {
                Ok(ok) => match Self::normalize_projectile_path(&file, root_dir) {
                    Some(normalized_path) => {
                        library.insert(normalized_path, ok);
                    }
                    None => {
                        log::warn!(
                            "failed to normalize {}: path is not under a `data` directory. this file is ignored",
                            file.to_string_lossy()
                        );
                    }
                },
                Err(err) => {
                    log::warn!(
                        "failed to parse {}: {}. this file is ignored",
                        file.to_string_lossy(),
                        err
                    )
                }
            }
        }

        Ok(Self { library })
    }
}

#[derive(Debug, Clone)]
pub struct ProjectileLibrary {
    inner: Rc<ProjectileLibraryInner>,
}

impl ProjectileLibrary {
    pub fn parse(resource_directory: &Path) -> Result<Self, anyhow::Error> {
        if !resource_directory.is_dir() {
            anyhow::bail!(
                "resource root `{}` does not exist or is not a directory",
                resource_directory.display()
            );
        }

        Ok(ProjectileLibrary {
            inner: ProjectileLibraryInner::parse(resource_directory)?.into(),
        })
    }

    pub fn query(&self, path: &Path) -> Option<&ProjectileComponentDefinition> {
        self.inner.library.get(path)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::solver::damages::DamageTypes::*;
    use std::{fs, path::PathBuf};

    #[test]
    fn collect_xml() {
        let path = PathBuf::from("./resources/");
        ProjectileLibraryInner::collect_xml_files(&path).unwrap();
    }

    #[test]
    fn parse_xml_bullet_heavy() {
        let path = PathBuf::from("./resources/data/entities/projectiles/deck/bullet_heavy.xml");
        let parsed = ProjectileLibraryInner::parse_xml_tree(&path).unwrap();
        println!("{:#?}", parsed);

        assert_eq!(parsed.damage_by_types[&Projectile], 0.51);
    }

    #[test]
    fn parse_xml_grenade() {
        let path = PathBuf::from("./resources/data/entities/projectiles/deck/grenade.xml");
        let parsed = ProjectileLibraryInner::parse_xml_tree(&path).unwrap();
        println!("{:#?}", parsed);

        assert_eq!(parsed.damage_by_types[&Projectile], 1.3);
        assert_eq!(parsed.damage_by_types[&Fire], 0.5);
    }

    #[test]
    fn parse_xml_arrow() {
        let path = PathBuf::from("./resources/data/entities/projectiles/deck/arrow.xml");
        let parsed = ProjectileLibraryInner::parse_xml_tree(&path).unwrap();
        println!("{:#?}", parsed);

        assert_eq!(parsed.damage_by_types[&Slice], 0.2);
    }

    #[test]
    fn parse_all() {
        let path = PathBuf::from("./resources/");
        let parsed = ProjectileLibraryInner::parse(&path).unwrap();
        println!("Parsed {} projectiles.", parsed.library.len())
    }
}
