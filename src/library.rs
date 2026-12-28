use super::*;
pub(super) fn lines(v: &[String]) -> Div {
    col()
        .gap_1()
        .children(v.iter().map(|s| txt(s.clone(), 0xcbd5e0, 14.)))
}
pub(super) fn aug_list(v: &[String]) -> Div {
    col().gap_1().children(v.iter().enumerate().map(|(i, s)| {
        row()
            .p_2()
            .rounded_md()
            .bg(rgb(BG))
            .child(txt(format!("{:02}", i + 1), FADED, 12.))
            .child(txt(s.clone(), TEAL, 14.).flex_1())
    }))
}
pub(super) fn body() -> Div {
    col().min_h_0().flex_1().gap_3()
}
pub(super) fn empty() -> Div {
    card().child(muted("当前筛选下没有条目。"))
}
pub(super) fn section_heroes<'a>(
    db: &'a Catalog,
    selected: &'a str,
) -> impl Iterator<Item = (&'a String, &'a Hero)> {
    shop::QUICK_GROUPS
        .into_iter()
        .flat_map(|(attr, _)| db.hero_group(attr))
        .filter(move |(key, _)| selected.is_empty() || *key == selected)
}

pub(super) struct SouvenirSection<'a> {
    pub(super) owner: Option<&'a str>,
    pub(super) items: Vec<(&'a String, &'a Item)>,
}

pub(super) fn souvenir_sections<'a>(
    db: &'a Catalog,
    selected: &'a str,
    include: impl Fn(&Item) -> bool,
) -> impl Iterator<Item = SouvenirSection<'a>> {
    let mut groups = std::collections::BTreeMap::new();
    for (key, item) in db.items_for(selected, true) {
        if include(item) {
            groups
                .entry(item.exclusive_to.as_deref())
                .or_insert_with(Vec::new)
                .push((key, item));
        }
    }
    section_heroes(db, selected)
        .map(|(key, _)| Some(key.as_str()))
        .chain([None])
        .filter_map(move |owner| {
            groups
                .remove(&owner)
                .map(|items| SouvenirSection { owner, items })
        })
}

impl Desk {
    pub(super) fn section_heading(&self, owner: Option<&str>) -> Div {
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

    pub fn mark(&self, k: &str, label: &str, cx: &Context<Self>) -> Stateful<Div> {
        let set = self.s.collected.contains(k);
        button(
            format!("{} {}", if set { "✓" } else { "○" }, label),
            Act::Mark(k.into()),
            set,
            cx,
        )
        .when(set && self.db.heroes.contains_key(k), |d| {
            d.border_color(rgb(N5_GREEN))
                .text_color(rgb(N5_GREEN))
                .bg(rgb(N5_BG))
                .font_weight(FontWeight::SEMIBOLD)
        })
    }
    pub fn roster(&self, narrow: bool, cx: &Context<Self>) -> Div {
        let filters = ["全部", "力量", "敏捷", "智力", "全才"];
        let mut list = self.surface().gap_2();
        let mut count = 0;
        let mut heroes = shop::QUICK_GROUPS
            .into_iter()
            .flat_map(|(attr, _)| self.quick_group(attr))
            .peekable();
        let all_cleared = self.uncleared_only && heroes.peek().is_none();
        for (k, h) in heroes {
            if self.v.filter != 0 && !h.attribute.starts_with(filters[self.v.filter]) {
                continue;
            }
            count += 1;
            let height = if narrow { 36. } else { 48. };
            let hero = row()
                .flex_none()
                .w(px(if narrow { 166. } else { 204. }))
                .rounded_md()
                .child(self.icon(k, height))
                .child(col().gap_0().child(bold(h.name.clone(), 16.)).child(txt(
                    pct(h.rate),
                    GOLD,
                    13.,
                )));
            let mut entry = collection_border(row(), self.s.collected.contains(k))
                .flex_none()
                .p(px(6.))
                .rounded_lg()
                .bg(rgb(PANEL))
                .child(tap(hero, Act::Hero(k.clone()), cx));
            for (i, plan) in h.picks.iter().enumerate() {
                let last = self.s.plans.get(k).copied().unwrap_or_default() == i
                    && self.s.runs.contains_key(&plan.post);
                let choice = col()
                    .flex_1()
                    .min_w_0()
                    .p_2()
                    .rounded_md()
                    .bg(rgb(RAISED))
                    .gap_1()
                    .child(
                        row()
                            .child(bold(plan.role.clone(), 14.))
                            .when(last, |r| r.child(fill()).child(txt("上次", TEAL, 12.))),
                    )
                    .child(
                        row().gap_1().children(
                            plan.gear
                                .iter()
                                .map(|g| self.icon(&g.id, if narrow { 19. } else { 24. })),
                        ),
                    );
                let action = if last {
                    Act::Hero(k.clone())
                } else {
                    Act::UsePlan(k.clone(), i)
                };
                entry = entry.child(tap(choice, action, cx));
            }
            list = list.child(entry);
        }
        if count == 0 {
            list = list.child(if all_cleared {
                card().child(txt(
                    "所有英雄均已通关 N5，可在右侧选择「所有」查看配装。",
                    N5_GREEN,
                    14.,
                ))
            } else {
                empty()
            })
        }
        body()
            .child(
                self.head("对局", format!("{count} 位英雄"))
                    .child(fill())
                    .child(self.filters(&filters, cx)),
            )
            .child(list)
    }
    fn item_row(&self, k: &str, x: &Item, cx: &Context<Self>) -> Div {
        let recipe = if let Some(r) = x.routes.first() {
            let mut l = r
                .iter()
                .map(|p| self.db.items[p].name.clone())
                .collect::<Vec<_>>();
            if x.scroll > 0 {
                l.push(format!("卷轴 {}", x.scroll))
            }
            l.join("  +  ")
        } else if x.kind == "event" {
            "奇遇获得，无法购买".into()
        } else {
            x.lines.first().cloned().unwrap_or_else(|| x.en.clone())
        };
        let recorded = self.s.collected.contains(k);
        let group = SharedString::from(format!("item-{k}"));
        row()
            .when(x.kind == "ant", |r| r.group(group.clone()))
            .when(x.is_sv() || x.is_ant(), |r| collection_border(r, recorded))
            .flex_none()
            .p_3()
            .bg(rgb(PANEL))
            .rounded_lg()
            .child(self.icon(k, 44.))
            .child(
                col()
                    .gap_0()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .child(bold(x.name.clone(), 16.))
                            .child(if let Some(owner) = &x.exclusive_to {
                                badge(format!("{}专属", self.db.heroes[owner].name), TEAL)
                            } else {
                                badge(x.label(), if x.is_ant() { GOLD } else { DIM })
                            })
                            .when(x.slots > 0, |r| r.child(muted(format!("{} 孔", x.slots))))
                            .when(x.routes.len() > 1, |r| {
                                r.child(badge(format!("{} 种配方", x.routes.len()), TEAL))
                            })
                            .when(recorded, |r| r.child(txt("✓", TEAL, 14.))),
                    )
                    .child(muted(recipe)),
            )
            .when(x.kind == "ant", |r| {
                r.child(
                    div()
                        .flex_none()
                        .invisible()
                        .group_hover(group, |s| s.visible())
                        .child(self.mark(k, "已合成", cx)),
                )
            })
            .child(
                txt(num(x.price), GOLD, 15.)
                    .w(px(48.))
                    .text_right()
                    .flex_none(),
            )
    }
    pub fn items(&self, cx: &Context<Self>) -> Div {
        let sv = self.v.tab == Tab::Souvenirs;
        let mut list = self.surface().gap_2();
        let mut count = 0;
        if sv {
            list = list.gap_4();
            for section in souvenir_sections(&self.db, &self.s.hero, |_| true) {
                count += section.items.len();
                let rows = section
                    .items
                    .into_iter()
                    .map(|(key, item)| self.item_row(key, item, cx));
                list = list
                    .child(self.section_heading(section.owner))
                    .child(col().flex_none().gap_2().children(rows));
            }
        } else {
            let mut xs = self.db.items_for(&self.s.hero, false);
            xs.retain(|(_, x)| match self.v.filter {
                0 => true,
                1 => x.is_ant(),
                2 => x.kind == "shop",
                _ => x.kind == "part",
            });
            xs.sort_by_key(|(_, x)| (!x.is_ant(), x.kind == "part"));
            count = xs.len();
            list = list.children(
                xs.into_iter()
                    .map(|(key, item)| self.item_row(key, item, cx)),
            );
        }
        if count == 0 {
            list = list.child(empty());
        }
        body()
            .child(
                self.head(
                    if sv { "纪念品" } else { "装备与合成" },
                    format!("{count} 件"),
                )
                .when(!sv, |r| {
                    r.child(fill())
                        .child(self.filters(&["全部", "古董", "商店", "组件"], cx))
                }),
            )
            .child(list)
    }
}
