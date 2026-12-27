use super::*;

// In order of rarity, from common through ancient.
const TIERS: [(&str, u32); 5] = [
    ("普通", 0x62db91),
    ("罕见", 0x6cafff),
    ("稀有", 0xc898ff),
    ("传说", 0xffc353),
    ("远古", 0xff8561),
];

pub(super) fn skill_key(name: &str) -> String {
    let words = name
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>();
    format!("skill_{}", words.join("_").to_ascii_lowercase())
}

pub(super) fn item_key(name: &str) -> Option<&'static str> {
    Some(match name {
        "物品基础属性" => "augment_item_stat_bonus",
        "物品主动技能" => "augment_item_active_bonus",
        "物品额外充能" => "augment_item_extra_charge",
        "相邻增幅" => "augment_support_adjacent",
        "强化增幅" => "augment_support_all",
        _ => return None,
    })
}

// The catalog stores a common percent sign on the final tier only.
// Split at the column boundary first because a label can itself contain '/'.
fn tiers(line: &str) -> Option<(&str, [&str; 5])> {
    let (label, series) = line.rsplit_once("  ")?;
    Some((
        label.trim_end(),
        series.split('/').collect::<Vec<_>>().try_into().ok()?,
    ))
}

fn value_columns() -> Div {
    row()
        .gap_0()
        .flex_none()
        .w(relative(0.59))
        .min_w(px(214.))
        .max_w(px(308.))
}

fn tier_labels(series: [&str; 5], levels: bool) -> [String; 5] {
    let percent = series[4].ends_with('%');
    series.map(|raw| match raw {
        "—" => "—".into(),
        _ if levels => format!("+{raw}"),
        _ if percent => format!("{}%", raw.trim_end_matches('%')),
        _ => raw.to_owned(),
    })
}

fn values(series: [&str; 5], levels: bool) -> Stateful<Div> {
    let labels = tier_labels(series, levels);
    value_columns()
        .children(labels.iter().zip(TIERS).map(|(value, (_, color))| {
            txt(value.clone(), if value == "—" { FADED } else { color }, 14.)
                .font_weight(FontWeight::SEMIBOLD)
                .flex_1()
                .text_center()
        }))
        .id(("tiers", next_id()))
        .tooltip(move |w, cx| {
            let hint = labels
                .iter()
                .zip(TIERS)
                .map(|(value, (tier, _))| format!("{tier} {value}"))
                .collect::<Vec<_>>()
                .join("    ");
            gpui_component::tooltip::Tooltip::new(hint).build(w, cx)
        })
}

fn metric(label: &str, series: [&str; 5], expanded: Option<bool>) -> Div {
    let caption = if let Some(open) = expanded {
        row()
            .gap_1()
            .child(txt(if open { "▾" } else { "▸" }, TEAL, 17.))
            .child(txt(label.to_owned(), TEAL, 14.))
    } else {
        txt(label.to_owned(), FG, 14.)
    };
    row()
        .w_full()
        .gap_1()
        .gap_y_0()
        .py(px(3.))
        .flex_wrap()
        .justify_end()
        .child(caption.flex_grow().flex_shrink_0())
        .child(values(series, expanded.is_some()))
}

// "+1 级 …" lines list the same stats at successive levels. Transpose them
// so the stat names appear once, with the values under their matching tier.
fn level_stats(line: &str) -> Option<Vec<(String, &str)>> {
    let (_, stats) = line.split_once(" 级 ")?;
    let mut fields = Vec::new();
    let mut name = Vec::new();
    for token in stats.split_whitespace() {
        if token.trim_end_matches('%').parse::<f32>().is_ok() {
            if name.is_empty() {
                return None;
            }
            fields.push((name.join(" "), token));
            name.clear();
        } else {
            name.push(token);
        }
    }
    (name.is_empty() && !fields.is_empty()).then_some(fields)
}

fn level_table(lines: &[&str]) -> Option<Div> {
    let levels = lines
        .iter()
        .map(|line| level_stats(line))
        .collect::<Option<Vec<_>>>()?;
    let first = levels.first()?;
    if levels.len() > 5
        || levels
            .iter()
            .any(|level| !level.iter().map(|f| &f.0).eq(first.iter().map(|f| &f.0)))
    {
        return None;
    }
    let rows = first.iter().enumerate().map(|(i, (name, _))| {
        let mut stats = value_columns();
        for _ in levels.len()..5 {
            stats = stats.child(fill());
        }
        for level in &levels {
            stats = stats.child(txt(level[i].1.to_owned(), FG, 14.).flex_1().text_center());
        }
        row()
            .gap_1()
            .py(px(3.))
            .child(txt(name.clone(), DIM, 14.).pl_2().flex_1().min_w_0())
            .child(stats)
    });
    Some(
        col()
            .gap_0()
            .mt_1()
            .py_1()
            .rounded_md()
            .bg(rgb(BG))
            .children(rows),
    )
}

fn card_header(icon: Div, name: &str) -> Div {
    row()
        .gap_2()
        .pb_2()
        .child(icon.size(px(32.)))
        .child(bold(name.to_owned(), 16.))
}

fn frame(title: impl IntoElement) -> Div {
    card().gap_0().p(px(14.)).child(title)
}

// Keep entire cards together, placing the next one in the shortest column.
// Use collapsed heights so opening level details never reorders the cards.
fn grid(columns: usize, cards: impl IntoIterator<Item = (Div, usize)>) -> Div {
    let mut lanes = (0..columns)
        .map(|_| (0usize, Vec::new()))
        .collect::<Vec<_>>();
    for (card, height) in cards {
        let (total, lane) = lanes.iter_mut().min_by_key(|(height, _)| *height).unwrap();
        lane.push(card);
        *total += height + 12;
    }
    row().gap_3().flex_none().items_start().children(
        lanes
            .into_iter()
            .map(|(_, cards)| col().gap_3().flex_1().min_w_0().children(cards)),
    )
}

fn augment_heroes<'a>(
    db: &'a Catalog,
    selected: &'a str,
) -> impl Iterator<Item = (&'a String, &'a Hero)> {
    shop::QUICK_GROUPS
        .into_iter()
        .flat_map(|(attr, _)| db.hero_group(attr))
        .filter(move |(key, _)| selected.is_empty() || *key == selected)
}

struct SouvenirSection<'a> {
    owner: Option<&'a str>,
    items: Vec<(&'a String, &'a Item)>,
}

fn souvenir_sections<'a>(
    db: &'a Catalog,
    selected: &'a str,
) -> impl Iterator<Item = SouvenirSection<'a>> {
    let mut groups = std::collections::BTreeMap::new();
    for (key, item) in db.items_for(selected, true) {
        if !item.augments.is_empty() {
            groups
                .entry(item.exclusive_to.as_deref())
                .or_insert_with(Vec::new)
                .push((key, item));
        }
    }
    augment_heroes(db, selected)
        .map(|(key, _)| Some(key.as_str()))
        .chain([None])
        .filter_map(move |owner| {
            groups
                .remove(&owner)
                .map(|items| SouvenirSection { owner, items })
        })
}

impl Desk {
    fn augment_heading(&self, owner: Option<&str>) -> Div {
        let mut heading = row().flex_none();
        if let Some(key) = owner {
            heading = heading
                .child(self.icon(key, 26.))
                .child(bold(self.db.heroes[key].name.clone(), 17.));
        } else {
            heading = heading.child(bold("通用", 17.));
        }
        heading.child(fill().h(px(1.)).bg(rgb(LINE)))
    }

    fn augment_card(
        &self,
        key: &str,
        title: impl IntoElement,
        groups: &[String],
        cx: &Context<Self>,
    ) -> (Div, usize) {
        let mut panel = frame(title);
        let mut height = 70;
        for group in groups {
            let mut lines = group.lines().peekable();
            let mut body = col().gap_0();
            let mut count = 0;
            while let Some(line) = lines.next() {
                count += 1;
                let Some((name, series)) = tiers(line) else {
                    body = body.child(txt(line.to_owned(), DIM, 14.));
                    continue;
                };
                if lines.peek().is_some_and(|next| next.starts_with('+')) {
                    let open = self.v.expanded_skills.contains(key);
                    body = body.child(tap(
                        metric(name, series, Some(open)).rounded_md(),
                        Act::SkillLevels(key.to_owned()),
                        cx,
                    ));
                    if open {
                        let details = lines.collect::<Vec<_>>();
                        body = body.child(
                            level_table(&details)
                                .unwrap_or_else(|| txt(details.join("\n"), DIM, 14.)),
                        );
                    }
                    break;
                }
                body = body.child(metric(name, series, None));
            }
            height += 12 + count * 28;
            panel = panel.child(
                col()
                    .gap_0()
                    .py(px(6.))
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .child(body.when(count > 1, |d| {
                        d.border_l_2()
                            .border_color(rgb(0x476176))
                            .pl(px(6.))
                            .ml(-px(8.))
                    })),
            );
        }
        (panel, height)
    }

    pub fn augments(&self, w: &Window, cx: &Context<Self>) -> Div {
        let columns = 1 + [1160., 1560., 1920.]
            .into_iter()
            .filter(|width| w.viewport_size().width >= px(*width))
            .count();
        let mut list = self.surface().gap_4();
        let mut n = 0;
        if self.v.filter == 0 {
            for (k, h) in augment_heroes(&self.db, &self.s.hero) {
                let skills = h.skills.iter().filter(|s| !s.augments.is_empty());
                let count: usize = skills.clone().map(|s| s.augments.len()).sum();
                if count == 0 {
                    continue;
                }
                n += count;
                list = list.child(self.augment_heading(Some(k)));
                list = list.child(grid(
                    columns,
                    skills.map(|s| {
                        let key = skill_key(&s.en);
                        let hint = if s.tags.is_empty() {
                            s.en.clone()
                        } else {
                            format!("{} · {}", s.en, s.tags)
                        };
                        let heading = card_header(self.icon(&key, 32.), &s.name)
                            .child(fill())
                            .child(muted(format!("{} 组", s.augments.len())))
                            .id(SharedString::from(key.clone()))
                            .tooltip(move |w, cx| {
                                gpui_component::tooltip::Tooltip::new(hint.clone()).build(w, cx)
                            });
                        self.augment_card(&key, heading, &s.augments, cx)
                    }),
                ));
            }
        } else if self.v.filter == 1 {
            for section in souvenir_sections(&self.db, &self.s.hero) {
                let cards = section.items.into_iter().map(|(k, x)| {
                    n += x.augments.len();
                    let title = card_header(self.icon(k, 32.), &x.name);
                    let (card, height) = self.augment_card(k, title, &x.augments, cx);
                    (
                        card.when(self.s.collected.contains(k), |r| collection_border(r, true)),
                        height,
                    )
                });
                list = list
                    .child(self.augment_heading(section.owner))
                    .child(grid(columns, cards));
            }
        } else {
            n = self.db.general.len();
            let cards = self.db.general.iter().map(|g| {
                let Some((label, series)) = tiers(g) else {
                    return (card().child(txt(g.clone(), FG, 15.)), 112);
                };
                let (name, description) = label.split_once(' ').unwrap_or((label, ""));
                let locked = description.starts_with("暂未开放 ");
                let title = card_header(
                    item_key(name)
                        .map(|id| self.icon(id, 32.))
                        .unwrap_or_else(div),
                    name,
                )
                .when(locked, |r| r.child(badge("暂未开放", DIM)));
                let panel = frame(title)
                    .child(
                        metric(description.trim_start_matches("暂未开放 "), series, None)
                            .border_t_1()
                            .border_color(rgb(LINE))
                            .pt_3(),
                    )
                    .when(locked, |r| r.opacity(0.65));
                (panel, 112)
            });
            list = list.child(grid(columns, cards));
        }
        if n == 0 {
            list = list.child(library::empty());
        }
        library::body()
            .child(
                self.head("强化", format!("{n} 组"))
                    .child(fill())
                    .child(self.filters(&["技能强化", "纪念品强化", "物品强化"], cx)),
            )
            .child(list)
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Catalog, augment_heroes, item_key, level_stats, level_table, skill_key, souvenir_sections,
        tier_labels, tiers,
    };
    use std::{collections::BTreeSet, path::Path};

    #[test]
    fn augment_sections_follow_quick_selection_and_end_with_shared_souvenirs() {
        let db = Catalog::read(Path::new("data/catalog.json")).unwrap();
        let order: Vec<_> = crate::shop::QUICK_GROUPS
            .into_iter()
            .flat_map(|(attr, _)| db.hero_group(attr))
            .map(|(key, _)| key.as_str())
            .collect();
        assert_eq!(order.len(), db.heroes.len());
        for selected in std::iter::once("").chain(order.iter().copied()) {
            let expected: Vec<_> = order
                .iter()
                .copied()
                .filter(|k| selected.is_empty() || *k == selected)
                .collect();
            assert!(
                augment_heroes(&db, selected)
                    .map(|(k, _)| k.as_str())
                    .eq(expected.iter().copied())
            );
            let sections: Vec<_> = souvenir_sections(&db, selected).collect();
            assert!(
                sections
                    .iter()
                    .map(|s| s.owner)
                    .eq(expected.into_iter().map(Some).chain([None]))
            );
            let mut seen = BTreeSet::new();
            for section in sections {
                assert!(!section.items.is_empty());
                for (id, item) in section.items {
                    assert_eq!(section.owner, item.exclusive_to.as_deref());
                    assert!(seen.insert(id));
                }
            }
            let available = db
                .items_for(selected, true)
                .into_iter()
                .filter(|(_, item)| !item.augments.is_empty())
                .map(|(id, _)| id)
                .collect();
            assert_eq!(seen, available);
        }
    }

    #[test]
    fn tier_units_and_gaps_stay_in_their_columns() {
        let (label, series) = tiers("治疗/伤害  —/—/0.25/0.5/1%").unwrap();
        assert_eq!(label, "治疗/伤害");
        assert_eq!(
            tier_labels(series, false),
            ["—", "—", "0.25%", "0.5%", "1%"]
        );
        assert_eq!(
            tier_labels(["—", "—", "—", "1", "2"], true),
            ["—", "—", "—", "+1", "+2"]
        );
        assert!(tiers("伤害  10/20").is_none());
    }

    #[test]
    fn level_details_keep_chinese_names_and_signed_values() {
        let fields = level_stats("+1 级 施法 / 跳跃距离 850 减速 -5.5% 魔耗 0").unwrap();
        assert_eq!(
            fields,
            [
                ("施法 / 跳跃距离".into(), "850"),
                ("减速".into(), "-5.5%"),
                ("魔耗".into(), "0")
            ]
        );
        assert!(level_table(&["+1 级 伤害 20", "+2 级 范围 25"]).is_none());
    }

    #[test]
    fn bundled_augment_cards_have_icons_and_complete_series() {
        let db = Catalog::read(Path::new("data/catalog.json")).unwrap();
        let mut keys = BTreeSet::new();
        let skills = db
            .heroes
            .values()
            .flat_map(|h| &h.skills)
            .filter(|s| !s.augments.is_empty());
        for skill in skills.clone() {
            assert!(keys.insert(skill_key(&skill.en)), "{}", skill.name);
        }
        for entry in &db.general {
            let (label, _) = tiers(entry).unwrap();
            let (title, _) = label.split_once(' ').unwrap();
            assert!(keys.insert(item_key(title).unwrap().to_owned()));
        }
        for key in keys {
            assert!(
                Path::new("data/icons").join(format!("{key}.png")).is_file(),
                "{key}"
            );
        }
        let groups = skills
            .flat_map(|s| &s.augments)
            .chain(
                db.items
                    .values()
                    .filter(|item| item.is_sv())
                    .flat_map(|item| &item.augments),
            )
            .chain(&db.general);
        for group in groups {
            let mut lines = group.lines().peekable();
            while let Some(line) = lines.next() {
                let (_, series) = tiers(line).unwrap_or_else(|| panic!("{line}"));
                if lines.peek().is_some_and(|line| line.starts_with('+')) {
                    let details = lines.collect::<Vec<_>>();
                    let active = series.iter().filter(|&&v| v != "—").collect::<Vec<_>>();
                    assert_eq!(details.len(), active.len());
                    for (detail, level) in details.iter().zip(active) {
                        assert!(detail.starts_with(&format!("+{level} 级 ")));
                    }
                    assert!(level_table(&details).is_some(), "{line}");
                    break;
                }
            }
        }
    }
}
