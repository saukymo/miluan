//! The bundled database stays read-only. A failed or interrupted update never
//! replaces a working snapshot. Personal progress is not part of either cache.
use crate::model::{Catalog, Stat};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::{collections::BTreeMap as Map, fs, path::Path, process::Command};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};

#[derive(Deserialize)]
struct Names {
    gear: Map<u32, String>,
    mods: Map<String, String>,
}

#[derive(Deserialize)]
struct Overview {
    level: u32,
    updated: String,
    since: String,
    heroes: Vec<Summary>,
}
#[derive(Deserialize)]
struct Summary {
    hero_id: u32,
    img: String,
    runs: u32,
    win_rate: f64,
}

#[derive(Deserialize)]
struct Sample {
    level: u32,
    updated: String,
    since: String,
    hero_id: u32,
    runs: u32,
    win_rate: f64,
    souvenirs: Souvenirs,
    augments: Augments,
    items: Items,
}
#[derive(Deserialize)]
struct Souvenirs {
    starting: Vec<Entry>,
    later: Vec<Entry>,
}
#[derive(Deserialize)]
struct Augments {
    rows: Vec<Entry>,
}
#[derive(Deserialize)]
struct Items {
    r#final: Vec<Entry>,
}
#[derive(Deserialize)]
struct Entry {
    key: Option<String>,
    item_id: Option<u32>,
    name: Option<String>,
    runs: u32,
    pick_rate: Option<f64>,
    win_rate: Option<f64>,
}
#[derive(Serialize, Deserialize)]
struct Snapshot {
    updated: String,
    since: String,
    heroes: Map<String, Usage>,
}
#[derive(Serialize, Deserialize)]
struct Usage {
    runs: u32,
    rate: f64,
    usage: Vec<Vec<Stat>>,
}

fn timestamp(t: &str) -> Result<OffsetDateTime, String> {
    OffsetDateTime::parse(t, &Rfc3339).map_err(|_| "统计时间无效".into())
}
impl Snapshot {
    fn apply(self, db: &mut Catalog) -> Result<(), String> {
        if timestamp(&self.updated)? < timestamp(&db.updated)?
            || timestamp(&self.since)? >= timestamp(&self.updated)?
        {
            return Err("统计时间早于当前快照或时间范围无效".into());
        }
        if self.heroes.len() != db.heroes.len() {
            return Err("统计英雄数不符".into());
        }
        for (id, h) in &self.heroes {
            if !db.heroes.contains_key(id)
                || h.usage.len() != 4
                || h.runs == 0
                || !(0.0..=1.0).contains(&h.rate)
                || h.usage.iter().enumerate().any(|(i, group)| {
                    group.len() < 3
                        || group.iter().any(|row| {
                            row.runs == 0
                                || row.name.is_empty()
                                || !(0.0..=1.0).contains(&row.rate)
                                || !(0.0..=1.0).contains(&row.pick)
                                || (i != 2
                                    && db
                                        .items
                                        .get(&row.id)
                                        .is_none_or(|item| item.is_sv() != (i < 2)))
                        })
                })
            {
                return Err(format!("英雄 {id} 统计不完整"));
            }
        }
        for (k, v) in self.heroes {
            let hero = db.heroes.get_mut(&k).unwrap();
            hero.runs = v.runs;
            hero.rate = v.rate;
            hero.usage = v.usage;
        }
        db.updated = self.updated;
        db.since = self.since;
        Ok(())
    }
}

fn compile(
    db: &Catalog,
    names: &Names,
    list: Overview,
    details: Vec<Sample>,
) -> Result<Snapshot, String> {
    let mut heroes = Map::new();
    if list.level != 5 || list.heroes.len() != db.heroes.len() || details.len() != list.heroes.len()
    {
        return Err("缺少完整 N5 汇总".into());
    }
    for (row, d) in list.heroes.into_iter().zip(details) {
        let k = row
            .img
            .rsplit('/')
            .next()
            .and_then(|x| x.split('.').next())
            .unwrap_or("");
        if !db.heroes.contains_key(k)
            || d.hero_id != row.hero_id
            || d.runs != row.runs
            || d.win_rate != row.win_rate
            || d.level != 5
            || d.updated != list.updated
            || d.since != list.since
        {
            return Err("N5 采样批次不一致，请稍后重试".into());
        }
        let groups = [
            d.souvenirs.starting,
            d.souvenirs.later,
            d.augments.rows,
            d.items.r#final,
        ];
        let usage = groups
            .into_iter()
            .enumerate()
            .map(|(i, rows)| {
                let mut stats = rows
                    .into_iter()
                    .filter(|r| r.runs > 0)
                    .filter_map(|r| {
                        let (id, name) = match i {
                            2 => (String::new(), names.mods.get(&r.key?).cloned().or(r.name)?),
                            3 => {
                                let id = names.gear.get(&r.item_id?)?;
                                (id.clone(), db.items.get(id)?.name.clone())
                            }
                            _ => {
                                let id = r.key?;
                                let item = db.items.get(&id)?;
                                (id, item.name.clone())
                            }
                        };
                        Some(Stat {
                            id,
                            name,
                            runs: r.runs,
                            rate: r.win_rate?,
                            pick: r.pick_rate?,
                        })
                    })
                    .collect::<Vec<_>>();
                stats.sort_by_key(|s| std::cmp::Reverse(s.runs));
                stats
            })
            .collect();
        heroes.insert(
            k.to_string(),
            Usage {
                runs: d.runs,
                rate: d.win_rate,
                usage,
            },
        );
    }
    Ok(Snapshot {
        updated: list.updated,
        since: list.since,
        heroes,
    })
}

fn fetch<T: serde::de::DeserializeOwned>(key: &str) -> Result<T, String> {
    #[cfg(target_os = "windows")]
    let mut cmd = {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("curl.exe");
        c.creation_flags(0x08000000);
        c
    };
    #[cfg(not(target_os = "windows"))]
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args(["-q"]);
    #[cfg(target_os = "windows")]
    cmd.args([
        "--retry",
        "2",
        "--retry-connrefused",
        "--retry-max-time",
        "45",
    ]);
    let out = cmd
        .args([
            "-fsS",
            "--compressed",
            "--connect-timeout",
            if cfg!(target_os = "windows") {
                "18"
            } else {
                "7"
            },
            "--max-time",
            if cfg!(target_os = "windows") {
                "35"
            } else {
                "20"
            },
            "--max-filesize",
            "4194304",
        ])
        .arg(format!("https://midwaystats.com/data/levels/5/{key}.json"))
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("无法取得 N5 数据，请检查网络".into());
    }
    serde_json::from_slice(&out.stdout).map_err(|e| format!("统计数据格式变更 {key} · {e}"))
}

fn unpack(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut data = Vec::with_capacity(bytes.len() * 5);
    flate2::read::ZlibDecoder::new(bytes)
        .read_to_end(&mut data)
        .map_err(|e| e.to_string())?;
    Ok(data)
}

fn names() -> Result<Names, String> {
    let data = unpack(include_bytes!(concat!(env!("OUT_DIR"), "/names.z")))?;
    serde_json::from_slice(&data).map_err(|e| e.to_string())
}

fn download(db: &Catalog) -> Result<Snapshot, String> {
    let names = names()?;
    let list: Overview = fetch("heroes")?;
    if list.level != 5 || list.heroes.len() != db.heroes.len() {
        return Err("N5 汇总不完整".into());
    }
    let details = fetch_details(&list)?;
    compile(db, &names, list, details)
}

// One curl process can reuse its HTTPS connections across all 31 Windows requests.
// File outputs allow curl to rewind a partially downloaded response on retry.
#[cfg(target_os = "windows")]
fn fetch_details(list: &Overview) -> Result<Vec<Sample>, String> {
    use std::os::windows::process::CommandExt;
    let dir = tempfile::tempdir().map_err(|e| e.to_string())?;
    let ids = list
        .heroes
        .iter()
        .map(|row| row.hero_id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let result = Command::new("curl.exe")
        .creation_flags(0x08000000)
        .current_dir(dir.path())
        .args([
            "-q",
            "-fsS",
            "--compressed",
            "--fail-early",
            "--parallel",
            "--parallel-max",
            "3",
            "--connect-timeout",
            "18",
            "--max-time",
            "35",
            "--retry",
            "2",
            "--retry-all-errors",
            "--retry-max-time",
            "60",
            "--max-filesize",
            "4194304",
            "-o",
            "#1.json",
        ])
        .arg(format!(
            "https://midwaystats.com/data/levels/5/heroes/{{{ids}}}.json"
        ))
        .output()
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(format!("N5 样本下载中断（{}）", result.status));
    }
    list.heroes
        .iter()
        .map(|row| read_json(&dir.path().join(format!("{}.json", row.hero_id))))
        .collect()
}

#[cfg(not(target_os = "windows"))]
fn fetch_details(list: &Overview) -> Result<Vec<Sample>, String> {
    let mut details = Vec::new();
    for batch in list.heroes.chunks(4) {
        std::thread::scope(|s| -> Result<(), String> {
            let handles = batch
                .iter()
                .map(|hero| s.spawn(move || fetch(&format!("heroes/{}", hero.hero_id))))
                .collect::<Vec<_>>();
            for job in handles {
                details.push(job.join().map_err(|_| "统计工作线程中断")??)
            }
            Ok(())
        })?;
    }
    Ok(details)
}
fn read_json<T: serde::de::DeserializeOwned>(p: &Path) -> Result<T, String> {
    serde_json::from_slice(&fs::read(p).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn compatible(current: &Catalog, new: &Catalog) -> bool {
    new.build >= current.build
        && new.date >= current.date
        && new.hot >= current.hot
        && current.items.keys().eq(new.items.keys())
        && current.heroes.keys().eq(new.heroes.keys())
}

fn newer(current: &Catalog, new: &Catalog) -> bool {
    new.build > current.build
        || new.date > current.date
        || new.hot > current.hot
        || matches!((timestamp(&new.updated), timestamp(&current.updated)), (Ok(new), Ok(old)) if new > old)
}

pub fn load(home: &Path) -> Result<Catalog, String> {
    let mut db = Catalog::from_slice(&unpack(include_bytes!(concat!(
        env!("OUT_DIR"),
        "/catalog.z"
    )))?)?;
    if let Ok(new) = Catalog::read(&home.join("reference.json"))
        && compatible(&db, &new)
        && newer(&db, &new)
        && crate::assets::check(&new).is_ok()
    {
        db = new;
    }
    if let Ok(cache) = read_json::<Snapshot>(&home.join("n5.json")) {
        let _ = cache.apply(&mut db);
    }
    Ok(db)
}

#[cfg(target_os = "windows")]
fn sync_reference() -> Result<(Vec<u8>, &'static str), String> {
    use std::os::windows::process::CommandExt;
    // Only the explicit developer sync command needs the project and game files.
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = exe
        .ancestors()
        .skip(1)
        .take(3)
        .find(|dir| dir.join("tools/update.mjs").is_file() && dir.join("Cargo.toml").is_file())
        .ok_or("完整同步需要在装有游戏和更新工具的项目目录运行。")?;
    let out = Command::new("node.exe")
        .current_dir(root)
        .args(["tools/update.mjs", "--online"])
        .creation_flags(0x08000000)
        .output()
        .map_err(|e| e.to_string())?;
    let partial = String::from_utf8_lossy(&out.stdout).contains("REFERENCE_UNCHANGED");
    if !out.status.success() || partial {
        let _ = fs::write(root.join("work/sync.log"), &out.stderr);
    }
    if !out.status.success() {
        return Err("更新失败，请查看 work/sync.log".into());
    }
    let bytes = fs::read(root.join("data/catalog.json")).map_err(|e| e.to_string())?;
    Ok((
        bytes,
        if partial {
            "统计已更新，中文图鉴保留上次快照。"
        } else {
            "已核对本机图鉴与 N5 统计。"
        },
    ))
}

#[cfg(not(target_os = "windows"))]
fn sync_reference() -> Result<(Vec<u8>, &'static str), String> {
    let out = Command::new("/usr/bin/ssh")
        .args([
            "-o",
            "BatchMode=yes",
            "-o",
            "ConnectTimeout=6",
            "-o",
            "ServerAliveInterval=5",
            "-o",
            "ServerAliveCountMax=2",
            "windows",
            r"type D:\Projects\miluan\data\catalog.json",
        ])
        .output()
        .map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err("连接 Windows 失败，请确认主机在线".into());
    }
    Ok((out.stdout, "已同步 Windows 图鉴。"))
}

pub fn refresh(home: &Path, sync: bool) -> Result<(Catalog, &'static str), String> {
    let mut db = load(home)?;
    fs::create_dir_all(home).map_err(|e| e.to_string())?;
    let mut tmp = tempfile::NamedTempFile::new_in(home).map_err(|e| e.to_string())?;
    if sync {
        use std::io::Write;
        let (bytes, message) = sync_reference()?;
        let mut new = Catalog::from_slice(&bytes)?;
        if !compatible(&db, &new) {
            return Err("Windows 图鉴较旧或与当前图标库不兼容".into());
        }
        if !newer(&db, &new) {
            return Ok((db, "图鉴与 Windows 一致。"));
        }
        crate::assets::check(&new)?;
        if let Ok(stats) = read_json::<Snapshot>(&home.join("n5.json")) {
            let _ = stats.apply(&mut new);
        }
        if timestamp(&new.updated)? < timestamp(&db.updated)? {
            return Err("Windows 统计过旧，请先更新 N5 统计".into());
        }
        tmp.write_all(&bytes).map_err(|e| e.to_string())?;
        tmp.persist(home.join("reference.json"))
            .map_err(|e| e.to_string())?;
        return Ok((new, message));
    }
    let snapshot = download(&db)?;
    serde_json::to_writer(tmp.as_file(), &snapshot).map_err(|e| e.to_string())?;
    snapshot.apply(&mut db)?;
    tmp.persist(home.join("n5.json"))
        .map_err(|e| e.to_string())?;
    Ok((db, "已校验并更新全部英雄的 N5 统计。"))
}

pub fn check_assets(db: &Catalog) -> Result<(), String> {
    names()?;
    crate::assets::check(db)
}
