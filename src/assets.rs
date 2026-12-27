use crate::{augments, model::Catalog, upgrades};
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

#[derive(rust_embed::Embed)]
#[folder = "data/icons/"]
struct Artwork;

pub struct Icons;

impl AssetSource for Icons {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if let Some(name) = path.strip_prefix("icons/") {
            return Ok(Artwork::get(name).map(|file| file.data));
        }
        let data = match path {
            "upgrades/cog.png" => Some(include_bytes!("upgrades/blessing_cog.png").as_slice()),
            _ => upgrades::symbol(path),
        };
        Ok(data.map(Cow::Borrowed))
    }

    fn list(&self, prefix: &str) -> gpui::Result<Vec<SharedString>> {
        let mut names: Vec<SharedString> = upgrades::SYMBOLS
            .iter()
            .map(|(name, _)| *name)
            .chain(["upgrades/cog.png"])
            .filter(|path| path.starts_with(prefix))
            .map(Into::into)
            .collect();
        names.extend(
            Artwork::iter()
                .map(|name| format!("icons/{name}"))
                .filter(|path| path.starts_with(prefix))
                .map(SharedString::from),
        );
        Ok(names)
    }
}

pub fn check(db: &Catalog) -> Result<(), String> {
    let check_icon = |key: &str| match Artwork::get(&format!("{key}.png")) {
        Some(file) if file.data.starts_with(b"\x89PNG\r\n\x1a\n") => Ok(()),
        _ => Err(format!("缺少图标或格式错误 {key}")),
    };
    check_icon("miluan")?;
    for key in db.heroes.keys().chain(db.items.keys()) {
        check_icon(key)?;
    }
    for skill in db
        .heroes
        .values()
        .flat_map(|hero| &hero.skills)
        .filter(|s| !s.augments.is_empty())
    {
        check_icon(&augments::skill_key(&skill.en))?;
    }
    for entry in &db.general {
        let name = entry.split_whitespace().next().unwrap_or_default();
        check_icon(augments::item_key(name).ok_or_else(|| format!("未知物品强化 {name}"))?)?;
    }
    Ok(())
}
