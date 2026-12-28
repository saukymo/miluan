use super::model::*;
use std::{collections::BTreeSet, io::Cursor, path::Path};
fn db() -> Catalog {
    Catalog::read(Path::new("data/catalog.json")).unwrap()
}
#[test]
fn counts_and_modes() {
    let c = db();
    let h = &c.heroes;
    assert_eq!(h.len(), 31);
    assert_eq!(
        h.values()
            .flat_map(|x| &x.skills)
            .map(|s| s.augments.len())
            .sum::<usize>(),
        569
    );
    let posts: BTreeSet<_> = h
        .values()
        .flat_map(|x| &x.picks)
        .map(|p| {
            assert_eq!(p.level, 5);
            p.post
        })
        .collect();
    assert_eq!(posts.len(), 62);
    for (kind, count) in [
        ("ant", 36),
        ("shop", 38),
        ("part", 108),
        ("souvenir", 184),
        ("locked", 2),
        ("event", 1),
    ] {
        assert_eq!(c.items.values().filter(|x| x.kind == kind).count(), count)
    }
    for hero in h.values() {
        for p in &hero.picks {
            assert!(p.gear.iter().all(|g| !c.items[&g.id].is_sv()));
            assert!(p.sv.iter().all(|s| c.items[s].is_sv()))
        }
        for id in hero
            .ant
            .iter()
            .chain(&hero.shop)
            .chain(&hero.flex)
            .chain(&hero.start)
        {
            assert!(c.items.contains_key(id))
        }
    }
    assert_eq!(c.trees.len(), 8);
    let mut points = 0;
    for route in &c.trees {
        assert_eq!(route.nodes.len(), 8);
        for node in &route.nodes {
            assert!(!node.effect.is_empty() && node.cost > 0);
            assert!(
                super::upgrades::symbol(&node.name).is_some(),
                "{}",
                node.name
            );
            points += node.cost;
        }
    }
    assert_eq!(points, 146);
}
#[test]
fn every_alternative_balances_and_toggles() {
    let c = db();
    assert_eq!(c.items["item_dc_trident"].routes.len(), 4);
    assert_eq!(c.items["item_dc_apex"].routes.len(), 3);
    assert_eq!(c.items["item_dc_telescope"].price, 5415);
    assert_eq!(c.items["item_dc_paladin_sword"].price, 4850);
    for (k, x) in &c.items {
        for i in 0..x.routes.len() {
            let mut r = Run::default();
            r.routes.insert(k.clone(), i);
            let n = c.part(k, k.clone(), &r);
            assert_eq!(n.remaining(), x.price);
            assert!(!n.done);
            n.toggle(&mut r);
            let n = c.part(k, k.clone(), &r);
            assert_eq!(n.remaining(), 0);
            assert!(n.done);
            n.toggle(&mut r);
            assert!(r.bought.is_empty())
        }
    }
}
#[test]
fn same_component_different_slots_and_groups() {
    let c = db();
    let k = "item_dc_vambrace";
    let mut r = Run::default();
    let n = c.part(k, "a".into(), &r);
    assert_eq!(n.children[0].id, n.children[1].id);
    n.children[0].toggle(&mut r);
    let n = c.part(k, "a".into(), &r);
    assert!(n.children[0].done && !n.children[1].done && !n.done);
    assert_eq!(n.remaining(), n.price - n.children[0].price);
    let other = c.part(k, "b".into(), &r);
    assert_eq!(other.remaining(), other.price);
    r.routes.insert("a".into(), 1);
    assert_eq!(c.part(k, "a".into(), &r).remaining(), n.price);
    r.routes.insert("a".into(), 0);
    assert!(c.part(k, "a".into(), &r).children[0].done)
}
#[test]
fn independent_progress_survives_restart() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("p.json");
    let mut s = Progress {
        hero: "axe".into(),
        ..Default::default()
    };
    let c = db();
    let a = c.heroes["axe"].picks[0].post;
    let b = c.heroes["axe"].picks[1].post;
    s.runs.entry(a).or_default().bought.insert("x".into());
    s.collected.insert("axe".into());
    s.save(&file).unwrap();
    s.plans.insert("axe".into(), 1);
    s.save(&file).unwrap();
    let loaded = Progress::load(&file).unwrap();
    assert!(loaded.collected.contains("axe"));
    assert_eq!(loaded.plan(&c).post, b);
    assert!(!loaded.runs.contains_key(&b));
    assert!(loaded.runs[&a].bought.contains("x"));
    std::fs::write(&file, b"xxx").unwrap();
    assert!(Progress::load(&file).is_err())
}
#[test]
fn fixed_n5_calculator_matches_reference() {
    let cases = [
        (40, 90, 0, 62, 56, 5574, 44),
        (0, 100, 0, 86, 86, 7998, 62),
        (0, 5, 0, 127, 7, 7971, 91),
        (40, 50, 10, 73, 37, 5637, 52),
        (50, 65, 100, 54, 36, 4446, 39),
        (60, 80, 0, 37, 30, 3217, 27),
        (79, 100, 0, 2, 2, 186, 1),
        (79, 90, 25, 2, 2, 186, 1),
        (79, 50, 0, 3, 2, 247, 2),
        (79, 5, 0, 3, 1, 215, 2),
        (79, 5, 80, 2, 1, 154, 1),
        (79, 5, 130, 1, 1, 93, 1),
        (79, 5, 170, 1, 1, 93, 1),
        (79, 95, 180, 0, 0, 0, 0),
        (80, 95, 0, 0, 0, 0, 0),
        (40, 90, 10000, 0, 0, 0, 0),
        (1, 45, 1, 105, 48, 7941, 75),
        (76, 35, 11, 10, 4, 738, 7),
        (29, 60, 178, 79, 48, 6355, 57),
        (75, 100, 0, 10, 10, 930, 7),
    ];
    for (level, rate, balance, games, wins, earned, hours) in cases {
        let r = LevelProgress {
            level,
            rate,
            balance,
        }
        .estimate();
        assert_eq!(
            (r.games, r.wins, r.earned, r.hours),
            (games, wins, earned, hours)
        );
    }
    assert_eq!(LevelProgress::default().estimate().need, 5560);
}
#[test]
fn migrate_saved_calculator_and_keep_hero_progress() {
    let old =
        r#"{"hero":"sniper","collected":["axe"],"calc":[55,144,4,82,36,2,16,41,9],"climb":true}"#;
    let s: Progress = serde_json::from_str(old).unwrap();
    assert_eq!(
        s.calc,
        LevelProgress {
            level: 55,
            rate: 80,
            balance: 144
        }
    );
    assert_eq!(s.hero, "sniper");
    assert!(s.collected.contains("axe"));
    let data = serde_json::to_string(&s).unwrap();
    assert!(!data.contains("climb"));
    assert_eq!(
        serde_json::from_str::<Progress>(&data).unwrap().calc,
        s.calc
    );
}
#[test]
fn icon_recognition_uses_local_templates() {
    use image::{DynamicImage, GenericImage, ImageFormat};
    let dir = Path::new("data/icons");
    let c = db();
    let keys: Vec<_> = c
        .items
        .iter()
        .filter(|(_, v)| v.kind == "souvenir")
        .map(|(k, _)| k.clone())
        .collect();
    let id = "item_dark_carnival_relic_commanders_warhorn";
    let icon = image::open(dir.join(format!("{id}.png")))
        .unwrap()
        .resize_exact(54, 40, image::imageops::FilterType::Triangle);
    let mut test = DynamicImage::new_rgb8(120, 80);
    test.copy_from(&icon, 18, 20).unwrap();
    let mut data = Cursor::new(vec![]);
    test.write_to(&mut data, ImageFormat::Png).unwrap();
    let found = crate::recognize::detect(data.into_inner(), dir.into(), keys.clone());
    assert_eq!(found, [id]);
    let mut data = Cursor::new(vec![]);
    test.grayscale()
        .write_to(&mut data, ImageFormat::Png)
        .unwrap();
    assert!(crate::recognize::detect(data.into_inner(), dir.into(), keys).is_empty())
}

#[test]
fn every_plan_expands_to_every_purchasable_slot() {
    let c = db();
    let mut s = Progress::default();
    for (k, h) in &c.heroes {
        for (n, plan) in h.picks.iter().enumerate() {
            s.select(&c, k.clone(), Some(n));
            assert_eq!(s.plan(&c).post, plan.post);
            let r = &s.runs[&plan.post];
            assert_eq!(r.open.len(), plan.gear.len());
            assert!(r.all_open(plan.gear.len()));
            let mut unique = BTreeSet::new();
            for (i, g) in plan.gear.iter().enumerate() {
                let root = c.part(&g.id, format!("{i}.{}", g.id), r);
                let groups = root.recipe_rows();
                if root.children.is_empty() {
                    assert!(groups.is_empty());
                    continue;
                }
                assert_eq!(groups[0].0, 0);
                let mut visible = BTreeSet::new();
                for (depth, node) in groups {
                    assert_eq!(node.key.matches('/').count(), depth);
                    for p in &node.children {
                        assert!(unique.insert(p.key.clone()));
                        if p.children.is_empty() {
                            visible.insert(p.key.clone());
                        }
                    }
                }
                assert_eq!(visible, root.flat().iter().map(|p| p.key.clone()).collect());
            }
            let r = s.runs.get_mut(&plan.post).unwrap();
            let g = &plan.gear[0];
            let key = format!("0.{}", g.id);
            let root = c.part(&g.id, key.clone(), r);
            root.flat()[0].toggle(r);
            r.short = true;
            r.open.clear();
            s.select(&c, k.clone(), Some(n));
            let r = &s.runs[&plan.post];
            assert!(r.all_open(plan.gear.len()) && !r.short);
            assert!(c.part(&g.id, key, r).flat()[0].done);
        }
    }
}

#[test]
fn packaged_app_loads_without_external_files() {
    use gpui::AssetSource;
    let home = tempfile::tempdir().unwrap();
    let db = crate::updates::load(home.path()).unwrap();
    crate::updates::check_assets(&db).unwrap();
    let artwork = crate::assets::Icons;
    let assets = artwork.list("icons/").unwrap();
    let paths = std::fs::read_dir("data/icons").unwrap();
    for path in paths {
        let path = path.unwrap().path();
        let key = format!("icons/{}", path.file_name().unwrap().to_str().unwrap());
        assert!(assets.iter().any(|name| name.as_ref() == key), "{key}");
        let image = artwork.load(&key).unwrap().unwrap();
        assert_eq!(
            image.as_ref(),
            std::fs::read(path).unwrap().as_slice(),
            "{key}"
        );
    }
    assert_eq!(std::fs::read_dir(home.path()).unwrap().count(), 0);
}

#[test]
fn broken_cache_preserves_bundled_data() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("reference.json"), b"{}").unwrap();
    std::fs::write(dir.path().join("n5.json"), b"{}").unwrap();
    let c = crate::updates::load(dir.path()).unwrap();
    assert_eq!(c.heroes.len(), 31);
    for k in c.heroes.keys().chain(c.items.keys()) {
        assert!(
            Path::new("data/icons").join(format!("{k}.png")).is_file(),
            "{k}"
        );
    }
}
#[test]
#[ignore = "Explicit network check for M5 release"]
fn check_n5_online() {
    let dir = tempfile::tempdir().unwrap();
    let (live, _) = crate::updates::refresh(dir.path(), false).unwrap();
    let cached = crate::updates::load(dir.path()).unwrap();
    assert_eq!(cached.updated, live.updated);
    for (k, h) in &live.heroes {
        assert_eq!(cached.heroes[k].runs, h.runs);
        assert_eq!(cached.heroes[k].usage, h.usage);
    }
    println!("{} heroes, {}", cached.heroes.len(), cached.updated);
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "Requires the personal SSH host windows"]
fn check_windows_sync() {
    let dir = tempfile::tempdir().unwrap();
    let (db, msg) = crate::updates::refresh(dir.path(), true).unwrap();
    println!("{} {}", db.build, msg);
}

#[test]
fn both_release_files_only_offer_six_hero_specific_final_items() {
    let cache = tempfile::tempdir().unwrap();
    let bundled = db();
    let actual = crate::updates::load(cache.path()).unwrap();
    let mut complete = 0;
    let mut total = 0;
    for (key, h) in &actual.heroes {
        for (index, plan) in h.picks.iter().enumerate() {
            let stored = &bundled.heroes[key].picks[index];
            assert_eq!(stored.post, plan.post);
            assert_eq!(stored.sv, plan.sv);
            assert_eq!(stored.gear.len(), 6);
            assert_eq!(plan.gear.len(), 6);
            let mut ids = BTreeSet::new();
            complete += usize::from(plan.gear.iter().all(|g| g.basis == Basis::Reported));
            for (g, other) in plan.gear.iter().zip(&stored.gear) {
                assert_eq!(g.id, other.id);
                assert_eq!(g.basis, other.basis);
                assert_eq!(g.original, other.original);
                assert!(ids.insert(&g.id));
                let item = &actual.items[&g.id];
                assert!(matches!(item.kind.as_str(), "shop" | "ant"));
                assert!(h.shop.contains(&g.id) || h.ant.contains(&g.id));
                assert!(!item.routes.is_empty() && item.price > 0);
                for target in h.shop.iter().chain(&h.ant).filter(|t| *t != &g.id) {
                    assert!(!actual.needs(target, &g.id), "{key} {} -> {target}", g.id);
                }
                if g.basis != Basis::Reported {
                    assert!(g.mods.is_empty());
                }
                match g.basis {
                    Basis::Upgrade => assert!(actual.needs(&g.id, &g.original)),
                    Basis::Replace | Basis::Fill => {
                        assert!(h.usage[3].iter().any(|row| row.id == g.id && row.runs > 0))
                    }
                    Basis::Reported => assert!(g.original.is_empty()),
                }
                total += 1;
            }
        }
    }
    assert_eq!(total, 372);
    assert!(complete > 0);
}

#[test]
fn reject_partial_duplicate_off_pool_and_intermediate_loadouts() {
    let mut c = db();
    for bad in [
        "item_sange",
        "item_ogre_axe",
        "item_aghanims_shard",
        "item_bfury",
        "item_dark_carnival_unwavering_condition",
    ] {
        let slot = &mut c.heroes.get_mut("sniper").unwrap().picks[0].gear[0].id;
        let saved = std::mem::replace(slot, bad.to_owned());
        assert!(c.check().is_err(), "accepted {bad}");
        c.heroes.get_mut("sniper").unwrap().picks[0].gear[0].id = saved;
    }
    let slot = &mut c.heroes.get_mut("sniper").unwrap().picks[0].gear;
    slot[0].id = slot[1].id.clone();
    assert!(c.check().is_err());

    let mut c = db();
    c.heroes.get_mut("sniper").unwrap().picks[0].gear.pop();
    assert!(c.check().is_err());
    let c = db();
    // Sange and Yasha is a finished item for Legion Commander, but Kez can upgrade it to Trident.
    assert!(c.is_final(&c.heroes["legion_commander"], "item_sange_and_yasha"));
    assert!(!c.is_final(&c.heroes["kez"], "item_sange_and_yasha"));
}

#[test]
fn quick_switch_covers_the_roster_and_restores_each_run() {
    let c = db();
    let mut covered = BTreeSet::new();
    let mut s = Progress::default();
    for (attr, _) in super::shop::QUICK_GROUPS {
        for (id, h) in c
            .heroes
            .iter()
            .filter(|(_, h)| h.attribute.starts_with(attr))
        {
            assert!(covered.insert(id));
            s.select(&c, id.clone(), None);
            let first = &s.runs[&s.plan(&c).post];
            assert!(first.bought.is_empty() && first.all_open(6) && !first.short);
            s.select(&c, id.clone(), Some(1));
            let plan = &h.picks[1];
            let run = s.runs.get_mut(&plan.post).unwrap();
            let item = &plan.gear[0].id;
            let root = c.part(item, format!("0.{item}"), run);
            root.flat()[0].toggle(run);
            run.open.remove(&1);
            run.short = true;
        }
    }
    assert_eq!(covered.len(), c.heroes.len());
    s.select(&c, String::new(), None);
    assert!(s.hero.is_empty());
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join("progress.json");
    s.save(&path).unwrap();
    let mut s = Progress::load(&path).unwrap();
    assert!(s.hero.is_empty());
    assert_eq!(s.runs.len(), c.heroes.len() * 2);
    for (id, h) in &c.heroes {
        s.select(&c, id.clone(), None);
        let plan = s.plan(&c);
        assert_eq!(plan.post, h.picks[1].post);
        let run = &s.runs[&plan.post];
        assert!(run.short && !run.open.contains(&1));
        let item = &plan.gear[0].id;
        assert!(c.part(item, format!("0.{item}"), run).flat()[0].done);
        assert!(s.runs[&h.picks[0].post].bought.is_empty());
    }
}

#[test]
fn quick_selection_includes_every_recipe_and_both_souvenir_pools() {
    let c = db();
    let visible = |hero, sv| {
        c.items_for(hero, sv)
            .into_iter()
            .map(|(k, _)| k.as_str())
            .collect::<BTreeSet<_>>()
    };
    let equipment = visible("", false);
    let souvenirs = visible("", true);
    assert_eq!(equipment.len(), 183);
    assert_eq!(souvenirs.len(), 186);
    for (id, h) in &c.heroes {
        let gear = visible(id, false);
        let pool = visible(id, true);
        assert_eq!(
            pool,
            h.start.iter().chain(&h.flex).map(String::as_str).collect()
        );
        assert!(pool.is_subset(&souvenirs));
        assert!(gear.is_subset(&equipment));
        for &key in &equipment {
            let needed = h.shop.iter().chain(&h.ant).any(|root| c.needs(root, key));
            assert_eq!(gear.contains(key), needed, "{id} / {key}");
        }
    }
}

#[test]
fn exclusive_souvenirs_lead_the_catalog_and_augment_lists() {
    let c = db();
    let all = c.items_for("", true);
    assert_eq!(
        all.iter()
            .take_while(|(_, x)| x.exclusive_to.is_some())
            .count(),
        125
    );
    for (id, x) in &all {
        let owners: Vec<_> = c
            .heroes
            .iter()
            .filter(|(_, hero)| hero.start.contains(id) || hero.flex.contains(id))
            .map(|(key, _)| key)
            .collect();
        assert_eq!(
            x.exclusive_to.as_ref(),
            (owners.len() == 1).then(|| owners[0])
        );
    }
    for hero in c.heroes.keys().map(String::as_str).chain([""]) {
        let items = c.items_for(hero, true);
        for augments in [false, true] {
            let mut shared = false;
            for (id, item) in &items {
                if augments && item.augments.is_empty() {
                    continue;
                }
                if let Some(owner) = &item.exclusive_to {
                    assert!(!shared, "{hero} / {id}");
                    assert!(hero.is_empty() || owner == hero);
                } else {
                    shared = true;
                }
            }
        }
    }
}

#[test]
fn souvenir_collection_tracks_the_selected_hero_without_losing_marks() {
    let c = db();
    let mut s = Progress::default();
    s.collected
        .insert("item_dark_carnival_relic_raging_rotor".into());
    for (hero, total, marked) in [("axe", 35, 1), ("kez", 35, 0), ("", 184, 1), ("axe", 35, 1)] {
        s.select(&c, hero.into(), None);
        let keys = c.collectible_souvenirs(&s.hero);
        assert_eq!(keys.len(), total);
        assert_eq!(
            keys.iter()
                .filter(|key| s.collected.contains(**key))
                .count(),
            marked
        );
        assert!(keys.iter().all(|key| c.items[*key].kind == "souvenir"));
    }
}

#[test]
fn upgrade_simulation_fills_and_refunds_only_connected_nodes() {
    let c = db();
    let routes = &c.trees;
    let mut sim = super::upgrades::Simulation::default();
    let shop = routes.iter().position(|t| t.name == "商店").unwrap();
    let skill = routes.iter().position(|t| t.name == "技能").unwrap();
    sim.toggle(routes, shop, 0, 0);
    assert_eq!(sim.spent(routes), 0);
    assert!(sim.bonuses(&routes[shop]).is_empty());
    sim.toggle(routes, shop, 3, 18);
    assert_eq!(sim.spent(routes), 6);
    assert_eq!(sim.bonuses(&routes[shop])[0], "初始金钱 +50");
    sim.toggle(routes, skill, 5, 18);
    assert_eq!(sim.spent(routes), 18);
    sim.toggle(routes, shop, 1, 18);
    assert_eq!(sim.spent(routes), 13);
    sim.toggle(routes, shop, 7, 18);
    assert_eq!(sim.spent(routes), 13);
    assert_eq!(sim.bonuses(&routes[shop]), ["初始金钱 +25"]);
    sim.toggle(routes, skill, 0, 18);
    assert_eq!(sim.spent(routes), 1);
    sim.toggle(routes, shop, 7, 18);
    assert_eq!(sim.spent(routes), 18);
    let bonuses = sim.bonuses(&routes[shop]);
    assert_eq!(bonuses.len(), 5);
    assert_eq!(bonuses[0], "初始金钱 +100");
    assert_eq!(bonuses[3], "免费刷新 +2 次");
    sim.toggle(routes, shop, 7, 18);
    assert_eq!(sim.spent(routes), 12);
    sim.toggle(routes, shop, 0, 18);
    assert_eq!(sim.spent(routes), 0);
    assert!(routes.iter().all(|route| sim.bonuses(route).is_empty()));
}

#[test]
fn bonuses_keep_flat_and_percentage_modifiers_separate() {
    let c = db();
    let full = |name: &str| {
        let mut sim = super::upgrades::Simulation::default();
        let i = c.trees.iter().position(|route| route.name == name).unwrap();
        sim.toggle(&c.trees, i, c.trees[i].nodes.len() - 1, 80);
        sim.bonuses(&c.trees[i])
    };
    assert_eq!(full("运气")[0], "运气 +36");
    assert_eq!(
        full("生存"),
        [
            "魔法抗性 +6%",
            "移速 +12",
            "护甲 +2",
            "闪避 +4%",
            "移速 +5%"
        ]
    );
    assert_eq!(
        full("进攻"),
        [
            "攻击力 +15",
            "攻速 +15",
            "攻击距离 +80（近战 +40）",
            "攻速 +5%",
            "吸血 +8%"
        ]
    );
    let upgrades = full("强化");
    assert_eq!(upgrades[0], "主属性 +9（全才各 +3）");
    assert_eq!(upgrades[3], "初始强化稀有度 +2 级");
    for route in &c.trees {
        let names = route.nodes.iter().map(|n| &n.name).collect::<BTreeSet<_>>();
        assert_eq!(full(&route.name).len(), names.len());
    }
    assert_eq!(
        super::upgrades::ROWS,
        [
            "强化",
            "相关资源",
            "进攻",
            "技能",
            "生存",
            "商店",
            "折扣",
            "运气"
        ]
    );
    let mut ordered: Vec<_> = c.trees.iter().map(|r| r.name.as_str()).collect();
    ordered.sort_by_key(|name| {
        super::upgrades::ROWS
            .iter()
            .position(|row| row == name)
            .unwrap()
    });
    assert_eq!(ordered, super::upgrades::ROWS);
}

#[test]
fn non_final_antiques_appear_in_antique_lists_without_becoming_final_gear() {
    let c = db();
    let non_final = [
        "item_dc_vambrace",
        "item_necronomicon",
        "item_necronomicon_2",
        "item_necronomicon_3",
        "item_dc_enchanted_quiver",
        "item_dc_fairy_trinket",
        "item_dc_quickening_charm",
        "item_vampire_fangs",
        "item_broom_handle",
        "item_pelt_of_the_old_wolf",
        "item_dc_keen_optic",
    ];
    let all_antiques: BTreeSet<_> = c
        .items_for("", false)
        .into_iter()
        .filter(|(_, x)| x.is_ant())
        .map(|(k, _)| k.as_str())
        .collect();
    assert_eq!(all_antiques.len(), 37);
    for id in non_final {
        let item = &c.items[id];
        assert_eq!(item.kind, "ant");
        assert!(item.is_ant());
        assert!(all_antiques.contains(id));
        for h in c.heroes.values() {
            assert!(!c.is_final(h, id), "{id} should not be final");
        }
    }
    let axe_antiques: BTreeSet<_> = c
        .items_for("axe", false)
        .into_iter()
        .filter(|(_, x)| x.is_ant())
        .map(|(k, _)| k.as_str())
        .collect();
    assert!(axe_antiques.contains("item_dc_vambrace"));
    assert!(axe_antiques.contains("item_broom_handle"));
    assert!(!axe_antiques.contains("item_necronomicon"));
}
