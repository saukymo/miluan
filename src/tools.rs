use super::*;

impl Desk {
    pub fn book(&self, cx: &Context<Self>) -> Div {
        let mut tabs = row().flex_none().w_full();
        let mut visible = Vec::new();
        for (i, title) in ["N5 通关", "纪念品", "古董合成"].iter().enumerate() {
            let all: Vec<_> = match i {
                0 => self.db.heroes.keys().collect(),
                1 => self.db.collectible_souvenirs(&self.s.hero),
                _ => self
                    .db
                    .items
                    .iter()
                    .filter(|(_, x)| x.kind == "ant")
                    .map(|(k, _)| k)
                    .collect(),
            };
            let n = all
                .iter()
                .filter(|k| self.s.collected.contains(**k))
                .count();
            tabs = tabs.child(tap(
                card()
                    .flex_1()
                    .p_3()
                    .border_color(rgb(if self.v.filter == i { TEAL } else { LINE }))
                    .child(
                        row()
                            .child(bold(title.to_string(), 16.))
                            .child(fill())
                            .child(txt(format!("{} / {}", n, all.len()), TEAL, 16.)),
                    )
                    .child(bar(n, all.len())),
                Act::Filter(i),
                cx,
            ));
            if i == self.v.filter {
                visible = all;
            }
        }
        let mut grid = row().flex_none().flex_wrap();
        for k in visible {
            let set = self.s.collected.contains(k);
            let name = if let Some(hero) = self.db.heroes.get(k) {
                &hero.name
            } else {
                &self.db.items[k].name
            };
            grid = grid.child(tap(
                collection_border(row(), set)
                    .w(px(242.))
                    .p_2()
                    .rounded_md()
                    .bg(rgb(if set { GREEN } else { PANEL }))
                    .child(self.icon(k, 32.))
                    .child(
                        txt(name.clone(), if set { TEAL } else { FG }, 14.)
                            .flex_1()
                            .truncate(),
                    )
                    .child(txt(
                        if set { "✓" } else { "○" },
                        if set { TEAL } else { FADED },
                        17.,
                    )),
                Act::Mark(k.clone()),
                cx,
            ));
        }
        col()
            .flex_1()
            .min_h_0()
            .gap_3()
            .child(self.head("收集记录", "点一下记录，再点取消   ·   自动保存在本机"))
            .child(tabs)
            .child(self.surface().child(grid))
    }
    pub fn calc(&self) -> Div {
        let progress = self.s.calc;
        let r = progress.estimate();
        let slider = |name: &'static str,
                      value: String,
                      min: &'static str,
                      max: &'static str,
                      state: &Entity<SliderState>| {
            col()
                .gap_1()
                .child(
                    row()
                        .child(bold(name, 16.))
                        .child(fill())
                        .child(txt(value, TEAL, 19.).font_weight(FontWeight::SEMIBOLD)),
                )
                .child(
                    row().h(px(30.)).child(
                        Slider::new(state)
                            .horizontal()
                            .bg(rgb(TEAL))
                            .text_color(rgb(FG)),
                    ),
                )
                .child(row().child(muted(min)).child(fill()).child(muted(max)))
        };
        let inputs = card()
            .p_5()
            .gap_5()
            .flex_1()
            .min_w_0()
            .child(slider(
                "当前等级",
                format!("{} 级", progress.level),
                "0 级",
                "80 级",
                &self.level_slider,
            ))
            .child(slider(
                "胜率",
                format!("{}%", progress.rate),
                "5%",
                "100%",
                &self.rate_slider,
            ))
            .child(
                row()
                    .pt_4()
                    .border_t_1()
                    .border_color(rgb(LINE))
                    .child(bold("现有齿轮", 16.))
                    .child(fill())
                    .child(
                        div()
                            .w(px(150.))
                            .child(Input::new(&self.balance).cleanable(false)),
                    ),
            );
        let heading = match (progress.level, r.games) {
            (80, _) => "已满级",
            (_, 0) => "齿轮已够升到 80 级",
            _ => "预计还需",
        };
        let result = card()
            .p_5()
            .gap_4()
            .flex_1()
            .min_w_0()
            .bg(rgb(0x162829))
            .border_color(rgb(0x315651))
            .child(
                row()
                    .child(bold(heading, 17.))
                    .child(fill())
                    .child(badge("N5 木偶王", TEAL)),
            )
            .child(
                row()
                    .child(txt(format!("{} 局", r.games), GOLD, 42.).font_weight(FontWeight::BOLD))
                    .child(fill())
                    .child(txt(format!("约 {} 小时", r.hours), FG, 18.)),
            )
            .child(txt(
                format!("{} 胜   ·   {} 负", r.wins, r.games - r.wins),
                TEAL,
                17.,
            ))
            .child(fill())
            .child(
                col()
                    .gap_2()
                    .pt_4()
                    .border_t_1()
                    .border_color(rgb(0x315651))
                    .child(
                        row()
                            .child(muted("距 80 级还差"))
                            .child(fill())
                            .child(bold(format!("{} 齿轮", num(r.need)), 16.)),
                    )
                    .child(
                        row()
                            .child(muted("预计可获得"))
                            .child(fill())
                            .child(bold(format!("{} 齿轮", num(r.earned)), 16.)),
                    ),
            );
        col().flex_1().min_h_0().gap_3()
          .child(self.head("满级倒计时","目标 80 级"))
          .child(self.surface()
            .child(div().flex().flex_row().flex_none().w_full().gap_4().child(inputs).child(result))
            .child(muted(format!("按 N5 估算，每胜一局 {WIN_COGS} 齿轮，每负一局 {LOSS_COGS} 齿轮，每局约 {MINUTES} 分钟。"))))
    }
}
