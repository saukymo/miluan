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
impl Desk {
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
    pub fn items(&self, cx: &Context<Self>) -> Div {
        let sv = self.v.tab == Tab::Souvenirs;
        let mut xs = self.db.items_for(&self.s.hero, sv);
        if !sv {
            xs.retain(|(_, x)| match self.v.filter {
                0 => true,
                1 => x.is_ant(),
                2 => x.kind == "shop",
                _ => x.kind == "part",
            });
            xs.sort_by_key(|(_, x)| (!x.is_ant(), x.kind == "part"));
        }
        let mut list = self.surface().gap_2();
        if xs.is_empty() {
            list = list.child(empty());
        }
        let count = xs.len();
        for (k, x) in xs {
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
            let r = row()
                .when(sv || x.is_ant(), |r| collection_border(r, recorded))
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
                .child(txt(num(x.price), GOLD, 15.).flex_none());
            list = list.child(r);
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
