use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap as Map, BTreeSet as Set},
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
pub struct Catalog {
    pub build: u32,
    pub date: String,
    pub hot: String,
    pub updated: String,
    pub since: String,
    pub heroes: Map<String, Hero>,
    pub items: Map<String, Item>,
    pub trees: Vec<Tree>,
    pub general: Vec<String>,
}
#[derive(Deserialize)]
pub struct Hero {
    pub name: String,
    #[serde(rename = "type")]
    pub attribute: String,
    pub skills: Vec<Skill>,
    pub shop: Vec<String>,
    pub ant: Vec<String>,
    pub start: Vec<String>,
    pub flex: Vec<String>,
    pub picks: Vec<Plan>,
    pub runs: u32,
    pub rate: f64,
    pub usage: Vec<Vec<Stat>>,
}
#[derive(Deserialize)]
pub struct Skill {
    pub name: String,
    pub en: String,
    pub tags: String,
    pub augments: Vec<String>,
}
#[derive(Deserialize)]
pub struct Plan {
    pub post: u32,
    pub rank: u32,
    pub role: String,
    pub level: u32,
    pub gear: Vec<Gear>,
    pub sv: Vec<String>,
}
#[derive(Deserialize)]
pub struct Gear {
    pub id: String,
    pub mods: String,
    #[serde(default)]
    pub basis: Basis,
    #[serde(default)]
    pub original: String,
}

#[derive(Default, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Basis {
    #[default]
    Reported,
    Upgrade,
    Replace,
    Fill,
}
impl Gear {
    pub fn note(&self, db: &Catalog, h: &Hero) -> String {
        let original = || db.items[&self.original].name.as_str();
        match self.basis {
            Basis::Reported => String::new(),
            Basis::Upgrade => format!(
                "配方升级   ·   通关时持有{}，按该英雄配方合成到最终形态",
                original()
            ),
            Basis::Replace | Basis::Fill => {
                let source = if self.basis == Basis::Replace {
                    format!("替换原记录中的{}", original())
                } else {
                    "补齐原记录的空位".into()
                };
                let count = h.usage[3]
                    .iter()
                    .find(|s| s.id == self.id)
                    .map(|s| format!("   ·   近期该英雄 N5 终局出现 {} 次", s.runs))
                    .unwrap_or_default();
                format!("建议补位   ·   {source}{count}")
            }
        }
    }
}
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct Stat {
    pub id: String,
    pub name: String,
    pub runs: u32,
    pub pick: f64,
    pub rate: f64,
}
#[derive(Deserialize)]
pub struct Item {
    pub name: String,
    pub en: String,
    pub kind: String,
    #[serde(skip)]
    pub exclusive_to: Option<String>,
    pub price: u32,
    pub slots: u32,
    pub scroll: u32,
    pub routes: Vec<Vec<String>>,
    pub lines: Vec<String>,
    pub augments: Vec<String>,
}
#[derive(Deserialize)]
pub struct Tree {
    pub name: String,
    #[serde(rename = "lines")]
    pub nodes: Vec<Upgrade>,
}

#[derive(Deserialize)]
#[serde(try_from = "String")]
pub struct Upgrade {
    pub name: String,
    pub effect: String,
    pub cost: u32,
}

impl TryFrom<String> for Upgrade {
    type Error = &'static str;

    fn try_from(line: String) -> Result<Self, Self::Error> {
        let (description, points) = line.rsplit_once(" · ").ok_or("缺少升级点数")?;
        let cost = points
            .strip_suffix(" 点")
            .and_then(|n| n.parse().ok())
            .ok_or("升级点数无效")?;
        let (name, effect) = description.split_once(' ').ok_or("缺少升级效果")?;
        Ok(Self {
            name: name.into(),
            effect: effect.into(),
            cost,
        })
    }
}
impl Item {
    pub fn label(&self) -> &'static str {
        match self.kind.as_str() {
            "shop" => "商店装备",
            "ant" => "古董",
            "event" => "奇遇限定",
            "part" => "合成组件",
            "locked" => "暂未开放",
            "scroll" => "卷轴",
            _ => "纪念品",
        }
    }
    pub fn is_sv(&self) -> bool {
        matches!(self.kind.as_str(), "souvenir" | "locked")
    }
    pub fn is_ant(&self) -> bool {
        matches!(self.kind.as_str(), "ant" | "event")
    }
}
pub fn storage() -> PathBuf {
    std::env::var_os("MILUAN_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            #[cfg(target_os = "macos")]
            let dir = PathBuf::from(std::env::var_os("HOME").expect("HOME"))
                .join("Library/Application Support/Miluan");
            #[cfg(not(target_os = "macos"))]
            let dir =
                PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join("Miluan");
            dir
        })
}
pub fn profile() -> PathBuf {
    storage().join("progress.json")
}
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Run {
    pub bought: Set<String>,
    pub routes: Map<String, usize>,
    pub open: Set<usize>,
    pub short: bool,
}
#[derive(Serialize, Deserialize, Default, Clone)]
#[serde(default)]
pub struct Progress {
    pub hero: String,
    pub plans: Map<String, usize>,
    pub runs: Map<u32, Run>,
    pub collected: Set<String>,
    pub calc: LevelProgress,
}
impl Run {
    pub fn expand_all(&mut self, count: usize) {
        self.open = (0..count).collect();
        self.short = false;
    }
    pub fn all_open(&self, count: usize) -> bool {
        (0..count).all(|i| self.open.contains(&i))
    }
}
impl Progress {
    pub fn select(&mut self, db: &Catalog, hero: String, index: Option<usize>) {
        self.hero = hero;
        // The empty selection is the whole roster. Keep each hero's saved run.
        if self.hero.is_empty() {
            return;
        }
        if let Some(i) = index {
            self.plans.insert(self.hero.clone(), i);
        }
        // Picking a plan explicitly expands the entire recipe. Returning to a
        // hero restores that run's filter, expanded rows and purchase state.
        if index.is_some() || !self.runs.contains_key(&self.plan(db).post) {
            self.expand_plan(db);
        }
    }
    pub fn expand_plan(&mut self, db: &Catalog) {
        let plan = self.plan(db);
        self.runs
            .entry(plan.post)
            .or_default()
            .expand_all(plan.gear.len());
    }
    pub fn load(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::default());
        }
        serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let base = path.parent().unwrap();
        fs::create_dir_all(base)?;
        let mut tmp = tempfile::NamedTempFile::new_in(base)?;
        tmp.write_all(&serde_json::to_vec_pretty(self)?)?;
        tmp.as_file().sync_all()?;
        tmp.persist(path)?;
        Ok(())
    }
    pub fn plan<'a>(&self, db: &'a Catalog) -> &'a Plan {
        let h = &db.heroes[&self.hero];
        &h.picks[self
            .plans
            .get(&self.hero)
            .copied()
            .unwrap_or_default()
            .min(h.picks.len() - 1)]
    }
}
#[derive(Debug, Clone)]
pub struct Part {
    pub key: String,
    pub id: String,
    pub name: String,
    pub price: u32,
    pub children: Vec<Part>,
    pub done: bool,
    pub variant: usize,
}
impl Part {
    pub fn flat(&self) -> Vec<&Part> {
        if self.children.is_empty() {
            vec![self]
        } else {
            self.children.iter().flat_map(Self::flat).collect()
        }
    }
    pub fn remaining(&self) -> u32 {
        self.flat()
            .iter()
            .filter(|n| !n.done)
            .map(|n| n.price)
            .sum()
    }
    pub fn toggle(&self, run: &mut Run) {
        for n in self.flat() {
            if self.done {
                run.bought.remove(&n.key);
            } else {
                run.bought.insert(n.key.clone());
            }
        }
    }
    // Keep each occurrence separate, including repeated children and recipe scrolls.
    pub fn recipe_rows(&self) -> Vec<(usize, &Part)> {
        fn append<'a>(p: &'a Part, depth: usize, rows: &mut Vec<(usize, &'a Part)>) {
            if p.children.is_empty() {
                return;
            }
            rows.push((depth, p));
            for child in &p.children {
                append(child, depth + 1, rows)
            }
        }
        let mut rows = Vec::new();
        append(self, 0, &mut rows);
        rows
    }
    pub fn variants(&self, db: &Catalog) -> Vec<&Part> {
        let mut all = vec![];
        if db.items.get(&self.id).is_some_and(|x| x.routes.len() > 1) {
            all.push(self)
        }
        for child in &self.children {
            all.extend(child.variants(db))
        }
        all
    }
}
impl Catalog {
    pub fn read(path: &Path) -> Result<Self, String> {
        Self::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
    }
    pub fn from_slice(bytes: &[u8]) -> Result<Self, String> {
        let mut d: Self = serde_json::from_slice(bytes).map_err(|e| e.to_string())?;
        d.check()?;
        // A starting souvenir can also be in another hero's flexible pool.
        for (key, item) in &mut d.items {
            if item.kind == "souvenir" {
                let mut owners = d
                    .heroes
                    .iter()
                    .filter(|(_, h)| h.start.iter().chain(&h.flex).any(|id| id == key));
                if let Some((hero, _)) = owners.next()
                    && owners.next().is_none()
                {
                    item.exclusive_to = Some(hero.clone());
                }
            }
        }
        Ok(d)
    }
    pub fn check(&self) -> Result<(), String> {
        for date in [&self.since, &self.updated] {
            if !date.is_ascii()
                || date.len() < 16
                || time::OffsetDateTime::parse(date, &time::format_description::well_known::Rfc3339)
                    .is_err()
            {
                return Err("统计日期无效".into());
            }
        }
        if self.heroes.len() < 31 || self.items.len() < 371 {
            return Err("数据不完整".into());
        }
        let mut post_ids = Set::new();
        for h in self.heroes.values() {
            if h.picks.len() != 2
                || h.picks.iter().any(|p| {
                    p.level != 5
                        || !post_ids.insert(p.post)
                        || p.gear.len() != 6
                        || p.gear
                            .iter()
                            .any(|g| self.items.get(&g.id).is_none_or(|x| x.is_sv()))
                        || p.sv
                            .iter()
                            .any(|k| !self.items.get(k).is_some_and(Item::is_sv))
                })
                || h.usage.len() != 4
                || h.shop
                    .iter()
                    .chain(&h.ant)
                    .chain(&h.start)
                    .chain(&h.flex)
                    .any(|k| !self.items.contains_key(k))
                || h.usage.iter().enumerate().any(|(i, stats)| {
                    i != 2 && stats.iter().any(|x| !self.items.contains_key(&x.id))
                })
            {
                return Err(h.name.clone());
            }
        }
        fn visit(db: &Catalog, k: &str, stack: &mut Vec<String>) -> Result<u32, String> {
            if stack.len() > 16 || stack.iter().any(|s| s == k) {
                return Err(k.into());
            }
            stack.push(k.into());
            let x = db.items.get(k).ok_or_else(|| k.to_string())?;
            for route in &x.routes {
                let mut total = x.scroll;
                for id in route {
                    total += visit(db, id, stack)?;
                }
                if total != x.price || route.is_empty() {
                    return Err(x.name.clone());
                }
            }
            stack.pop();
            Ok(x.price)
        }
        for k in self.items.keys() {
            visit(self, k, &mut vec![])?;
        }
        // Only traverse the recipe graph once all references and cycles have been checked.
        for h in self.heroes.values() {
            for plan in &h.picks {
                self.check_plan(h, plan)?;
            }
        }
        Ok(())
    }
    pub fn is_final(&self, h: &Hero, id: &str) -> bool {
        let Some(item) = self.items.get(id) else {
            return false;
        };
        let pool = || h.shop.iter().chain(&h.ant);
        matches!(item.kind.as_str(), "shop" | "ant")
            && !item.routes.is_empty()
            && item.price > 0
            && pool().any(|k| k == id)
            && !pool().any(|target| target != id && self.needs(target, id))
    }
    fn check_plan(&self, h: &Hero, p: &Plan) -> Result<(), String> {
        let mut ids = Set::new();
        for g in &p.gear {
            let valid = match g.basis {
                Basis::Reported | Basis::Fill => g.original.is_empty(),
                Basis::Upgrade | Basis::Replace => {
                    self.items.contains_key(&g.original)
                        && !self.is_final(h, &g.original)
                        && (self.needs(&g.id, &g.original) == (g.basis == Basis::Upgrade))
                }
            };
            if !valid
                || (g.basis != Basis::Reported && !g.mods.is_empty())
                || !ids.insert(&g.id)
                || !self.is_final(h, &g.id)
            {
                return Err(format!(
                    "{} 的方案 #{} 成装校验失败 · {}",
                    h.name, p.post, g.id
                ));
            }
        }
        Ok(())
    }
    pub fn part(&self, id: &str, key: String, run: &Run) -> Part {
        let x = &self.items[id];
        let variant = run
            .routes
            .get(&key)
            .copied()
            .unwrap_or(0)
            .min(x.routes.len().saturating_sub(1));
        let mut children = vec![];
        if let Some(row) = x.routes.get(variant) {
            for (i, p) in row.iter().enumerate() {
                children.push(self.part(p, format!("{key}/{variant}.{i}.{p}"), run))
            }
            if x.scroll > 0 {
                let key = format!("{key}/scroll");
                children.push(Part {
                    done: run.bought.contains(&key),
                    key,
                    id: String::new(),
                    name: format!("{}卷轴", x.name),
                    price: x.scroll,
                    children: vec![],
                    variant: 0,
                });
            }
        }
        let done = if children.is_empty() {
            run.bought.contains(&key)
        } else {
            children.iter().all(|p| p.done)
        };
        Part {
            key,
            id: id.into(),
            name: x.name.clone(),
            price: x.price,
            variant,
            children,
            done,
        }
    }
    pub fn needs(&self, root: &str, k: &str) -> bool {
        root == k
            || self.items[root]
                .routes
                .iter()
                .flatten()
                .any(|x| self.needs(x, k))
    }
    // Include all recipe branches, even if a material is itself shop equipment.
    pub fn hero_pool<'a>(&'a self, h: &'a Hero) -> Set<&'a str> {
        fn include<'a>(db: &'a Catalog, id: &'a str, pool: &mut Set<&'a str>) {
            if pool.insert(id) {
                for part in db.items[id].routes.iter().flatten() {
                    include(db, part, pool);
                }
            }
        }
        let mut pool = Set::new();
        for id in h.shop.iter().chain(&h.ant) {
            include(self, id, &mut pool);
        }
        pool.extend(h.start.iter().chain(&h.flex).map(String::as_str));
        pool
    }
    pub fn items_for(&self, hero: &str, souvenirs: bool) -> Vec<(&String, &Item)> {
        let selected = self.heroes.get(hero);
        let pool = selected.map(|h| self.hero_pool(h));
        let mut items = self
            .items
            .iter()
            .filter(|(k, x)| {
                x.kind != "scroll"
                    && x.is_sv() == souvenirs
                    && pool.as_ref().is_none_or(|ids| ids.contains(k.as_str()))
            })
            .collect::<Vec<_>>();
        if souvenirs {
            items.sort_by_key(|(id, item)| {
                (
                    item.exclusive_to.is_none(),
                    item.exclusive_to.as_deref(),
                    item.kind == "locked",
                    selected.is_some_and(|h| !h.start.contains(id)),
                )
            });
        }
        items
    }
    pub fn collectible_souvenirs(&self, hero: &str) -> Vec<&String> {
        self.items_for(hero, true)
            .into_iter()
            .filter(|(_, item)| item.kind == "souvenir")
            .map(|(key, _)| key)
            .collect()
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "SavedLevel")]
pub struct LevelProgress {
    pub level: u32,
    pub rate: u32,
    pub balance: u32,
}
impl Default for LevelProgress {
    fn default() -> Self {
        Self {
            level: 40,
            rate: 90,
            balance: 0,
        }
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum SavedLevel {
    Old([i32; 9]),
    Current { level: i32, rate: i32, balance: i32 },
}
impl From<SavedLevel> for LevelProgress {
    fn from(saved: SavedLevel) -> Self {
        let (level, rate, balance) = match saved {
            SavedLevel::Old(v) => (v[0], v[3], v[1]),
            SavedLevel::Current {
                level,
                rate,
                balance,
            } => (level, rate, balance),
        };
        Self {
            level: level.clamp(0, 80) as u32,
            rate: (rate.clamp(5, 100) as u32 + 2) / 5 * 5,
            balance: balance.clamp(0, 999999) as u32,
        }
    }
}

pub struct Estimate {
    pub need: u32,
    pub games: u32,
    pub wins: u32,
    pub earned: u32,
    pub hours: u32,
}

pub const WIN_COGS: u32 = 93;
pub const LOSS_COGS: u32 = 61;
pub const MINUTES: u32 = 43;
impl LevelProgress {
    pub fn estimate(self) -> Estimate {
        let cost = (self.level..80).map(|i| 20 + 2 * i).sum::<u32>();
        let need = cost.saturating_sub(self.balance);
        // Fixed N5 mode rounds the cumulative win count up to a whole game.
        let mut games = 0;
        let mut wins = 0;
        let mut earned = 0;
        while earned < need {
            games += 1;
            wins = (games * self.rate).div_ceil(100);
            earned = wins * WIN_COGS + (games - wins) * LOSS_COGS;
        }
        Estimate {
            need,
            games,
            wins,
            earned,
            hours: (games * MINUTES + 30) / 60,
        }
    }
}
