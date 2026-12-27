use super::*;

pub(super) const QUICK_GROUPS: [(&str, u32); 4] = [
    ("力量", 0xf39b83),
    ("敏捷", 0x98d692),
    ("智力", 0x8cc4f0),
    ("全才", 0xc3abf5),
];

impl Catalog {
    pub(super) fn hero_group(&self, attr: &'static str) -> impl Iterator<Item = (&String, &Hero)> {
        self.heroes
            .iter()
            .filter(move |(_, h)| h.attribute.starts_with(attr))
    }
}

impl Desk {
    pub(super) fn quick_group(&self, attr: &'static str) -> impl Iterator<Item = (&String, &Hero)> {
        self.db
            .hero_group(attr)
            .filter(|(key, _)| !self.uncleared_only || !self.s.collected.contains(*key))
    }

    pub(super) fn hero_portrait(&self, key: &str, width: f32, height: f32, border: u32) -> Div {
        let cleared = self.s.collected.contains(key);
        div()
            .relative()
            .flex_none()
            .w(px(width))
            .h(px(height))
            .rounded_md()
            .border_2()
            .border_color(rgb(if cleared { N5_GREEN } else { border }))
            .overflow_hidden()
            .child(self.icon(key, height).size_full().rounded_sm())
            .when(cleared, |d| {
                d.child(
                    txt("N5", BG, 10.)
                        .font_weight(FontWeight::BOLD)
                        .absolute()
                        .bottom_0()
                        .right_0()
                        .w(px(20.))
                        .line_height(px(13.))
                        .text_center()
                        .bg(rgb(N5_GREEN))
                        .rounded_tl_md(),
                )
            })
    }

    pub(super) fn quick_heroes(&self, w: &Window, cx: &Context<Self>) -> Div {
        let narrow = compact(w);
        let short = w.viewport_size().height < px(770.);
        let tile = if narrow { 58. } else { 62. };
        let padding = if narrow { 8. } else { 12. };
        let all = self.s.hero.is_empty() && !self.uncleared_only;
        let mut groups = col()
            .id("quick-heroes")
            .min_h_0()
            .flex_1()
            .overflow_y_scroll()
            .gap(px(if short { 10. } else { 18. }));
        let mut any = false;
        for (attr, color) in QUICK_GROUPS {
            let mut heroes = self.quick_group(attr).peekable();
            if heroes.peek().is_none() {
                continue;
            }
            any = true;
            let mut grid =
                row()
                    .flex_none()
                    .flex_wrap()
                    .gap_1()
                    .gap_y(px(if short { 4. } else { 8. }));
            for (k, h) in heroes {
                let active = k == &self.s.hero;
                let portrait = self.hero_portrait(
                    k,
                    tile,
                    if short { 32. } else { 36. },
                    if active { GOLD } else { SIDEBAR },
                );
                let name = h.name.clone();
                let status = if self.s.collected.contains(k) {
                    "N5 已通关"
                } else {
                    "N5 未通关"
                };
                let hint = format!("{} · {} · {status}", h.name, h.attribute);
                grid = grid.child(
                    tap(
                        col()
                            .flex_none()
                            .gap_0()
                            .w(px(tile))
                            .rounded_md()
                            .when(active, |d| d.bg(rgb(GOLD)))
                            .child(portrait)
                            .child(
                                txt(
                                    name,
                                    if active { BG } else { FG },
                                    if narrow { 11. } else { 12. },
                                )
                                .text_center()
                                .line_height(px(18.)),
                            ),
                        Act::Quick(k.clone()),
                        cx,
                    )
                    .when(active, |d| d.hover(|d| d.bg(rgb(GOLD))))
                    .tooltip(move |w, cx| {
                        gpui_component::tooltip::Tooltip::new(hint.clone()).build(w, cx)
                    }),
                );
            }
            groups = groups.child(
                col()
                    .flex_none()
                    .gap_1()
                    .child(
                        row()
                            .child(txt(attr, color, 14.).font_weight(FontWeight::SEMIBOLD))
                            .child(fill().h(px(1.)).bg(rgb(LINE))),
                    )
                    .child(grid),
            );
        }
        if !any {
            groups = groups.child(
                txt("所有英雄均已通关 N5", N5_GREEN, 14.)
                    .text_center()
                    .mt_4(),
            );
        }
        col()
            .flex_none()
            .h_full()
            .w(px(4. * tile + 3. * 4. + 2. * padding + 1.))
            .bg(rgb(SIDEBAR))
            .border_l_1()
            .border_color(rgb(LINE))
            .px(px(padding))
            .py(px(if short { 12. } else { 18. }))
            .gap(px(if short { 12. } else { 18. }))
            .child(
                row()
                    .flex_none()
                    .px_1()
                    .gap_1()
                    .child(bold("英雄快选", if narrow { 16. } else { 18. }))
                    .child(fill())
                    .child(button("未通关", Act::Uncleared, self.uncleared_only, cx))
                    .child(
                        button(
                            if all { "✓ 所有" } else { "所有" },
                            Act::Quick(String::new()),
                            all,
                            cx,
                        )
                        .w(px(70.))
                        .text_center(),
                    ),
            )
            .child(groups)
    }
    fn plan_souvenirs(&self, plan: &Plan) -> Div {
        let souvenirs = plan.sv.iter().map(|key| {
            collection_border(row(), self.s.collected.contains(key))
                .flex_none()
                .rounded_md()
                .px_1()
                .gap_1()
                .child(self.icon(key, 20.))
                .child(txt(self.db.items[key].name.clone(), FG, 13.))
        });
        row()
            .items_start()
            .child(muted("纪念品").flex_none())
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .flex_wrap()
                    .gap_y_1()
                    .children(souvenirs),
            )
    }
    pub fn play(&self, w: &Window, cx: &Context<Self>) -> Div {
        let narrow = compact(w);
        let h = &self.db.heroes[&self.s.hero];
        let plan = self.s.plan(&self.db);
        let blank = Run::default();
        let run = self.s.runs.get(&plan.post).unwrap_or(&blank);
        let roots: Vec<_> = plan
            .gear
            .iter()
            .enumerate()
            .map(|(i, g)| self.db.part(&g.id, format!("{i}.{}", g.id), run))
            .collect();
        let leaves: Vec<_> = roots.iter().flat_map(Part::flat).collect();
        let bought = leaves.iter().filter(|x| x.done).count();
        let remaining = roots.iter().map(Part::remaining).sum::<u32>();
        let title = row()
            .flex_none()
            .child(self.icon(&self.s.hero, 52.))
            .child(
                col()
                    .gap_0()
                    .child(bold(h.name.clone(), 22.))
                    .child(muted(h.attribute.clone())),
            )
            .child(fill())
            .child(self.mark(&self.s.hero, "N5 通关", cx));
        let mut plans = div().flex().flex_row().flex_none().gap_3();
        for (i, p) in h.picks.iter().enumerate() {
            let on = p.post == plan.post;
            plans = plans.child(tap(
                col()
                    .flex_1()
                    .min_w_0()
                    .p(px(if narrow { 8. } else { 12. }))
                    .rounded_lg()
                    .border_1()
                    .border_color(rgb(if on { TEAL } else { LINE }))
                    .bg(rgb(if on { 0x19302f } else { PANEL }))
                    .child(
                        row()
                            .child(badge(
                                if on { "已选" } else { "选用" },
                                if on { TEAL } else { DIM },
                            ))
                            .child(bold(p.role.clone(), 16.))
                            .child(fill())
                            .child(muted(format!("热门 #{}", p.rank))),
                    )
                    .child(
                        row()
                            .gap_1()
                            .children(p.gear.iter().enumerate().map(|(j, g)| {
                                let name = self.db.items[&g.id].name.clone();
                                let hint = if on {
                                    format!("定位到{name}")
                                } else {
                                    format!("选用此方案 · {name}")
                                };
                                let hint = if g.basis == Basis::Reported {
                                    hint
                                } else {
                                    format!("{hint} · 建议成装")
                                };
                                tap(
                                    self.icon(&g.id, 30.),
                                    if on { Act::Locate(j) } else { Act::Plan(i) },
                                    cx,
                                )
                                .tooltip(move |w, cx| {
                                    gpui_component::tooltip::Tooltip::new(hint.clone()).build(w, cx)
                                })
                            })),
                    )
                    .when(!p.sv.is_empty(), |card| card.child(self.plan_souvenirs(p))),
                Act::Plan(i),
                cx,
            ))
        }
        let all_open = run.all_open(roots.len());
        let summary = row()
            .flex_none()
            .mt_1()
            .child(bold("成装清单", 19.))
            .child(txt(format!("已购 {bought} / {}", leaves.len()), TEAL, 14.))
            .child(div().w(px(72.)).child(bar(bought, leaves.len())))
            .child(txt(format!("还需 {} 金", num(remaining)), GOLD, 15.))
            .child(fill())
            .child(button(
                if run.short {
                    "显示全部"
                } else {
                    "只看未买"
                },
                Act::Short,
                run.short,
                cx,
            ))
            .child(button(
                if all_open {
                    "全部收起"
                } else {
                    "全部展开"
                },
                Act::All(!all_open),
                false,
                cx,
            ));
        let mut list = self.surface().gap_2();
        let mut visible = 0;
        for (i, root) in roots.iter().enumerate() {
            if run.short && root.done {
                continue;
            }
            let row_index = visible;
            visible += 1;
            let open = run.open.contains(&i);
            let effects = open && self.v.effects.contains(&i);
            let parts = root.flat();
            let done = parts.iter().filter(|x| x.done).count();
            let item = &self.db.items[&root.id];
            let gear = &plan.gear[i];
            let toggler = button(
                if item.kind == "event" {
                    if root.done {
                        "✓ 已获得"
                    } else {
                        "标记获得"
                    }
                } else if root.done {
                    "✓ 已购"
                } else {
                    "整件买齐"
                },
                Act::Toggle(root.clone()),
                root.done,
                cx,
            );
            let mut group = card()
                .p_2()
                .gap_1()
                .when(root.done, |c| c.bg(rgb(0x152726)));
            let header = row()
                .child(tap(
                    row()
                        .flex_1()
                        .min_w_0()
                        .when(narrow, |r| r.gap_1())
                        .rounded_md()
                        .child(txt(if open { "▾" } else { "▸" }, TEAL, 17.))
                        .child(self.icon(&root.id, 32.))
                        .child(bold(root.name.clone(), 16.).flex_none())
                        .when(!narrow, |r| {
                            r.child(badge(item.label(), if item.is_ant() { GOLD } else { DIM }))
                                .child(muted(format!("{} 孔", item.slots)).flex_none())
                        })
                        .when(gear.basis != Basis::Reported, |r| {
                            r.child(badge(
                                if gear.basis == Basis::Upgrade {
                                    "配方升级"
                                } else {
                                    "建议补位"
                                },
                                GOLD,
                            ))
                        })
                        .child(fill())
                        .child(txt(
                            format!("{done}/{}", parts.len()),
                            if root.done { TEAL } else { DIM },
                            14.,
                        ))
                        .child(
                            txt(
                                if item.kind == "event" {
                                    "奇遇获取".into()
                                } else {
                                    format!("{} 金", num(root.remaining()))
                                },
                                GOLD,
                                14.,
                            )
                            .w(px(86.))
                            .text_right(),
                        ),
                    Act::Expand(i),
                    cx,
                ))
                .child(button(
                    if effects { "隐藏效果" } else { "效果" },
                    Act::Effects(i, row_index),
                    effects,
                    cx,
                ))
                .when(!narrow, |r| {
                    r.child(button(
                        if open { "收起" } else { "展开" },
                        Act::Expand(i),
                        false,
                        cx,
                    ))
                })
                .child(toggler);
            group = group.child(header);
            if open {
                for v in root.variants(&self.db) {
                    let routes = &self.db.items[&v.id].routes;
                    let mut variants = row().flex_wrap().child(muted(format!("{}路径", v.name)));
                    for (index, route) in routes.iter().enumerate() {
                        let label = route
                            .iter()
                            .map(|x| self.db.items[x].name.as_str())
                            .collect::<Vec<_>>()
                            .join(" + ");
                        variants = variants.child(button(
                            label,
                            Act::Variant(v.key.clone(), index),
                            index == v.variant,
                            cx,
                        ))
                    }
                    group = group.child(variants)
                }
                for (depth, parent) in root.recipe_rows() {
                    if run.short && parent.done {
                        continue;
                    }
                    let label = if depth == 0 {
                        "合成".to_string()
                    } else {
                        format!("└ {}", parent.name)
                    };
                    let mut recipe = row()
                        .pl(px(depth.min(3) as f32 * 12.))
                        .flex_wrap()
                        .gap_1()
                        .child(txt(label, if depth == 0 { DIM } else { TEAL }, 13.).mr_1());
                    for p in &parent.children {
                        if !run.short || !p.done {
                            recipe = recipe.child(self.part_button(p, cx))
                        }
                    }
                    group = group.child(recipe);
                }
                if item.kind == "event" {
                    group = group.child(muted("仅限奇遇奖励，商店无法购买。获得后可标记。"))
                }
                if gear.basis != Basis::Reported {
                    group = group.child(muted(gear.note(&self.db, h)));
                }
                if root.children.is_empty() && item.kind != "event" {
                    group = group.child(muted(format!("商店直购   ·   {} 金", num(root.price))));
                }
                if effects {
                    let mut info = col()
                        .gap_1()
                        .bg(rgb(BG))
                        .p_3()
                        .rounded_md()
                        .child(
                            row()
                                .flex_wrap()
                                .child(bold(root.name.clone(), 15.))
                                .child(muted(item.en.clone()))
                                .when(narrow, |r| {
                                    r.child(muted(format!("{} · {} 孔", item.label(), item.slots)))
                                })
                                .when(item.kind != "event", |r| {
                                    r.child(txt(format!("总价 {} 金", num(item.price)), GOLD, 13.))
                                })
                                .child(fill())
                                .when(item.kind == "ant", |r| {
                                    r.child(self.mark(&root.id, "已合成", cx))
                                }),
                        )
                        .child(library::lines(&item.lines));
                    if !item.augments.is_empty() {
                        info = info
                            .child(muted("可选强化    普通 / 罕见 / 稀有 / 传说 / 远古"))
                            .child(library::aug_list(&item.augments));
                    }
                    group = group.child(info);
                }
            } else if !root.done && parts.len() > 1 {
                let mut quick = row().pl(px(24.)).gap_1().flex_wrap();
                for part in parts {
                    if run.short && part.done {
                        continue;
                    }
                    let hint = format!(
                        "{}  ·  {} 金    {}",
                        part.name,
                        num(part.price),
                        if part.done {
                            "已购，点击撤销"
                        } else {
                            "点击标记已购"
                        }
                    );
                    quick = quick.child(
                        tap(
                            row()
                                .gap_1()
                                .p(px(3.))
                                .rounded_md()
                                .bg(rgb(if part.done { GREEN } else { BG }))
                                .child(txt(
                                    if part.done { "✓" } else { "○" },
                                    if part.done { TEAL } else { FADED },
                                    12.,
                                ))
                                .when(!part.id.is_empty(), |r| r.child(self.icon(&part.id, 20.)))
                                .when(part.id.is_empty(), |r| {
                                    r.child(txt(format!("卷{}", part.price), GOLD, 12.))
                                }),
                            Act::Toggle(part.clone()),
                            cx,
                        )
                        .tooltip(move |w, cx| {
                            gpui_component::tooltip::Tooltip::new(hint.clone()).build(w, cx)
                        }),
                    )
                }
                group = group.child(quick)
            }
            list = list.child(group);
        }
        if bought == leaves.len() {
            list = list.child(
                card()
                    .child(txt("✓  这套配装已买齐", TEAL, 20.))
                    .child(muted("要改动购买记录，显示全部后再点一次已购。")),
            )
        }
        col()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(title)
            .child(plans)
            .child(summary)
            .child(list)
    }
    fn part_button(&self, p: &Part, cx: &Context<Self>) -> Stateful<Div> {
        let color = if p.done { TEAL } else { FG };
        let left = p.remaining();
        let cost = if p.done {
            "已购".into()
        } else if left < p.price {
            format!("还需 {}", num(left))
        } else {
            num(left)
        };
        let mut hint = format!("{}   ·   {} 金", p.name, num(p.price));
        if let Some(item) = self.db.items.get(&p.id)
            && let Some(line) = item.lines.first()
        {
            hint.push_str(&format!("  {}", line.chars().take(52).collect::<String>()));
        }
        tap(
            row()
                .rounded_md()
                .px_2()
                .py_1()
                .gap_1()
                .bg(rgb(if p.done { GREEN } else { BG }))
                .child(txt(if p.done { "✓" } else { "○" }, color, 14.))
                .when(!p.id.is_empty(), |r| r.child(self.icon(&p.id, 22.)))
                .child(txt(p.name.clone(), color, 13.))
                .child(txt(cost, if p.done { TEAL } else { GOLD }, 12.)),
            Act::Toggle(p.clone()),
            cx,
        )
        .tooltip(move |w, cx| gpui_component::tooltip::Tooltip::new(hint.clone()).build(w, cx))
    }
}
