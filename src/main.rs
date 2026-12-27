#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod assets;
mod augments;
mod library;
mod model;
#[cfg(test)]
mod recognize;
mod shop;
#[cfg(test)]
mod tests;
mod tools;
mod updater;
mod updates;
mod upgrades;
use gpui::{div, prelude::*, px, rgb, *};
use gpui_component::{
    Root, Theme, ThemeMode,
    input::{Input, InputEvent, InputState},
    slider::{Slider, SliderEvent, SliderState},
};
use model::*;
use std::{cell::Cell, fs};

const BG: u32 = 0x10151c;
const PANEL: u32 = 0x19212c;
const RAISED: u32 = 0x212c39;
const FG: u32 = 0xeff3f8;
const DIM: u32 = 0xa3b1c2;
const LINE: u32 = 0x2c3948;
const GOLD: u32 = 0xf5c475;
const TEAL: u32 = 0x6ad8bb;
const GREEN: u32 = 0x193b39;
const FADED: u32 = 0x6c8196;
const AMBER: u32 = 0x403424;
const SIDEBAR: u32 = 0x141b24;
const N5_GREEN: u32 = 0x69e992;
const N5_BG: u32 = 0x163c28;
fn compact(w: &Window) -> bool {
    w.viewport_size().width < px(1200.)
}
fn row() -> Div {
    div().flex().flex_row().items_center().gap_2()
}
fn collection_border(view: Div, recorded: bool) -> Div {
    view.border_2()
        .border_color(if recorded { rgb(N5_GREEN) } else { rgba(0) })
}
fn col() -> Div {
    div().flex().flex_col().gap_2()
}
fn txt(s: impl Into<SharedString>, color: u32, sz: f32) -> Div {
    div()
        .text_color(rgb(color))
        .text_size(px(sz))
        .line_height(px(sz * 1.52))
        .child(s.into())
}
fn muted(s: impl Into<SharedString>) -> Div {
    txt(s, DIM, 13.)
}
fn bold(s: impl Into<SharedString>, sz: f32) -> Div {
    txt(s, FG, sz).font_weight(FontWeight::SEMIBOLD)
}
fn card() -> Div {
    col()
        .flex_none()
        .p_4()
        .rounded_lg()
        .bg(rgb(PANEL))
        .border_1()
        .border_color(rgb(LINE))
}
fn fill() -> Div {
    div().flex_1()
}
fn badge(s: impl Into<SharedString>, color: u32) -> Div {
    txt(s, color, 12.)
        .flex_none()
        .px_2()
        .py(px(2.))
        .rounded_md()
        .bg(rgb(if color == GOLD {
            AMBER
        } else if color == TEAL {
            GREEN
        } else {
            RAISED
        }))
}
fn bar(n: usize, total: usize) -> Div {
    div().h(px(4.)).w_full().bg(rgb(LINE)).rounded_full().child(
        div()
            .h_full()
            .bg(rgb(TEAL))
            .rounded_full()
            .w(relative(n as f32 / total.max(1) as f32)),
    )
}
fn num(n: u32) -> String {
    if n >= 1000 {
        format!("{},{:03}", n / 1000, n % 1000)
    } else {
        n.to_string()
    }
}
fn pct(x: f64) -> String {
    format!("{:.1}%", 100. * x)
}
thread_local! {static SEQ:Cell<usize>=const{Cell::new(0)};}
fn next_id() -> usize {
    SEQ.with(|n| {
        let v = n.get();
        n.set(v + 1);
        v
    })
}
fn tap(v: Div, a: Act, cx: &Context<Desk>) -> Stateful<Div> {
    v.id(("tap", next_id()))
        .cursor_pointer()
        .hover(|d| d.bg(rgb(0x334354)))
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.apply(a.clone(), cx)
        }))
}
fn button(s: impl Into<SharedString>, a: Act, on: bool, cx: &Context<Desk>) -> Stateful<Div> {
    tap(
        txt(s, if on { TEAL } else { DIM }, 14.)
            .flex_none()
            .bg(rgb(if on { GREEN } else { RAISED }))
            .py(px(6.))
            .px_3()
            .rounded_md()
            .border_1()
            .border_color(rgb(if on { 0x357864 } else { LINE })),
        a,
        cx,
    )
}
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Tab {
    #[default]
    Play,
    Items,
    Souvenirs,
    Augments,
    Tree,
    Book,
    Calc,
}
impl Tab {
    fn title(self) -> &'static str {
        match self {
            Self::Play => "对局",
            Self::Items => "装备",
            Self::Souvenirs => "纪念品",
            Self::Augments => "强化",
            Self::Tree => "齿轮升级",
            Self::Book => "收集记录",
            Self::Calc => "满级倒计时",
        }
    }
}
#[derive(Default)]
struct View {
    tab: Tab,
    filter: usize,
    effects: std::collections::BTreeSet<usize>,
    expanded_skills: std::collections::BTreeSet<String>,
}
impl View {
    fn new(tab: Tab) -> Self {
        Self {
            tab,
            ..Default::default()
        }
    }
}
#[derive(Clone)]
enum Act {
    CheckUpdate,
    DismissUpdate,
    Go(Tab),
    Filter(usize),
    SkillLevels(String),
    Upgrade(usize, usize),
    ResetUpgrades,
    Uncleared,
    Quick(String),
    Hero(String),
    UsePlan(String, usize),
    Effects(usize, usize),
    Plan(usize),
    Expand(usize),
    Locate(usize),
    All(bool),
    Toggle(Part),
    Variant(String, usize),
    Short,
    Mark(String),
}
enum UpdateState {
    Idle,
    Checking,
    Downloading(String),
    Installed(String),
}

impl UpdateState {
    fn message(&self) -> Option<String> {
        match self {
            Self::Idle => None,
            Self::Checking => Some("正在检查更新…".into()),
            Self::Downloading(v) => Some(format!("正在下载并安装 v{v}，可继续使用手册")),
            Self::Installed(v) => Some(format!("已安装 v{v}，下次打开生效")),
        }
    }
}

struct Desk {
    db: Catalog,
    s: Progress,
    uncleared_only: bool,
    v: View,
    slider_layout: Option<(Tab, Pixels)>,
    upgrade_limit: Entity<SliderState>,
    simulation: upgrades::Simulation,
    level_slider: Entity<SliderState>,
    rate_slider: Entity<SliderState>,
    balance: Entity<InputState>,
    _events: Vec<Subscription>,
    update_state: UpdateState,
    update_notice: Option<String>,
    notice: String,
    locked: bool,
    scroll: ScrollHandle,
}
impl Desk {
    fn new(db: Catalog, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let p = Progress::load(&profile());
        let locked = p.is_err();
        let notice = if locked {
            "进度文件无法读取，已暂停写入，原文件保留。".into()
        } else {
            String::new()
        };
        let mut s = p.unwrap_or_default();
        if !db.heroes.contains_key(&s.hero) {
            s.hero.clear()
        } else if !s.runs.contains_key(&s.plan(&db).post) {
            s.expand_plan(&db);
        }
        let upgrade_limit = cx.new(|_| SliderState::new().max(80.).step(1.).default_value(80.));
        let level_slider = cx.new(|_| {
            SliderState::new()
                .min(0.)
                .max(80.)
                .step(1.)
                .default_value(s.calc.level as f32)
        });
        let rate_slider = cx.new(|_| {
            SliderState::new()
                .min(5.)
                .max(100.)
                .step(5.)
                .default_value(s.calc.rate as f32)
        });
        let balance = cx.new(|cx| {
            InputState::new(w, cx)
                .placeholder("0")
                .default_value(if s.calc.balance == 0 {
                    String::new()
                } else {
                    s.calc.balance.to_string()
                })
                .validate(|v, _| v.len() <= 6 && v.bytes().all(|b| b.is_ascii_digit()))
        });
        let events = vec![
            cx.subscribe_in(
                &upgrade_limit,
                w,
                |this: &mut Self, slider, event: &SliderEvent, w, cx| {
                    let SliderEvent::Change(value) = event;
                    let used = this.simulation.spent(&this.db.trees);
                    if value.start() < used as f32 {
                        slider.update(cx, |s, cx| s.set_value(used as f32, w, cx));
                    }
                    cx.notify();
                },
            ),
            cx.subscribe(&level_slider, |this: &mut Self, _, e: &SliderEvent, cx| {
                let SliderEvent::Change(value) = e;
                this.set_calc(
                    LevelProgress {
                        level: value.start() as u32,
                        ..this.s.calc
                    },
                    cx,
                )
            }),
            cx.subscribe(&rate_slider, |this: &mut Self, _, e: &SliderEvent, cx| {
                let SliderEvent::Change(value) = e;
                this.set_calc(
                    LevelProgress {
                        rate: value.start() as u32,
                        ..this.s.calc
                    },
                    cx,
                )
            }),
            cx.subscribe(&balance, |this: &mut Self, input, e: &InputEvent, cx| {
                if matches!(e, InputEvent::Change) {
                    let value = input.read(cx).value().parse::<u32>().unwrap_or_default();
                    this.set_calc(
                        LevelProgress {
                            balance: value,
                            ..this.s.calc
                        },
                        cx,
                    )
                }
            }),
        ];
        Self {
            db,
            s,
            uncleared_only: false,
            v: View::new(Tab::Play),
            slider_layout: None,
            upgrade_limit,
            simulation: upgrades::Simulation::default(),
            level_slider,
            rate_slider,
            balance,
            _events: events,
            update_state: UpdateState::Idle,
            update_notice: None,
            notice,
            locked,
            scroll: ScrollHandle::new(),
        }
    }
    fn check_update(&mut self, manual: bool, cx: &mut Context<Self>) {
        if !matches!(self.update_state, UpdateState::Idle) {
            self.update_notice = self.update_state.message();
            cx.notify();
            return;
        }
        self.update_state = UpdateState::Checking;
        if manual {
            self.update_notice = self.update_state.message();
            cx.notify();
        }
        let task = cx.background_spawn(async { updater::available() });
        cx.spawn(async move |this, cx| {
            let result = match task.await {
                Ok(Some(release)) => {
                    if this
                        .update(cx, |this, cx| {
                            this.update_state = UpdateState::Downloading(release.version.clone());
                            this.update_notice = this.update_state.message();
                            cx.notify();
                        })
                        .is_err()
                    {
                        return;
                    }
                    cx.background_spawn(async move { updater::install_update(release) })
                        .await
                        .map(Some)
                }
                Ok(None) => Ok(None),
                Err(e) => Err(e),
            };
            let _ = this.update(cx, |this, cx| {
                this.update_state = UpdateState::Idle;
                let visible = this.update_notice.is_some();
                this.update_notice = match result {
                    Ok(Some(version)) => {
                        this.update_state = UpdateState::Installed(version);
                        this.update_state.message()
                    }
                    Ok(None) if visible => Some("已是最新版本".into()),
                    Err(e) if visible => Some(format!("更新失败 · {e}")),
                    _ => None,
                };
                cx.notify();
            });
        })
        .detach();
    }
    fn set_calc(&mut self, value: LevelProgress, cx: &mut Context<Self>) {
        if self.s.calc != value {
            self.s.calc = value;
            self.save();
            cx.notify();
        }
    }
    fn set_view(&mut self, v: View) {
        self.v = v;
        self.scroll = ScrollHandle::new();
    }
    fn save(&mut self) {
        if self.locked {
            return;
        }
        if let Err(e) = self.s.save(&profile()) {
            self.notice = format!("进度保存失败  {e}")
        }
    }
    fn apply(&mut self, a: Act, cx: &mut Context<Self>) {
        let pid = if self.s.hero.is_empty() {
            0
        } else {
            self.s.plan(&self.db).post
        };
        if !self.locked {
            self.notice.clear()
        }
        let mut save = true;
        match a {
            Act::CheckUpdate => return self.check_update(true, cx),
            Act::DismissUpdate => {
                self.update_notice = None;
                save = false;
            }
            Act::Go(t) => {
                self.set_view(View::new(t));
                save = false
            }
            Act::Uncleared => {
                self.uncleared_only = !self.uncleared_only;
                if self.v.tab == Tab::Play && self.s.hero.is_empty() {
                    self.scroll = ScrollHandle::new();
                }
                save = false;
            }
            Act::Quick(k) if self.s.hero == k => {
                if !k.is_empty() || !self.uncleared_only {
                    return;
                }
                self.uncleared_only = false;
                save = false;
            }
            Act::Quick(k) => {
                if k.is_empty() {
                    self.uncleared_only = false;
                }
                self.s.select(&self.db, k, None);
                if self.v.tab == Tab::Play {
                    self.set_view(View::new(Tab::Play));
                } else if matches!(self.v.tab, Tab::Items | Tab::Souvenirs | Tab::Augments)
                    || (self.v.tab == Tab::Book && self.v.filter == 1)
                {
                    self.scroll = ScrollHandle::new();
                }
            }
            Act::Hero(k) => {
                self.s.select(&self.db, k, None);
                self.set_view(View::new(Tab::Play));
            }
            Act::UsePlan(k, i) => {
                self.s.select(&self.db, k, Some(i));
                self.set_view(View::new(Tab::Play));
            }
            Act::Filter(i) => {
                self.v.filter = i;
                self.scroll = ScrollHandle::new();
                save = false
            }
            Act::SkillLevels(key) => {
                if !self.v.expanded_skills.remove(&key) {
                    self.v.expanded_skills.insert(key);
                }
                save = false;
            }
            Act::Upgrade(route, column) => {
                let limit = self.upgrade_limit.read(cx).value().start() as u32;
                self.simulation.toggle(&self.db.trees, route, column, limit);
                save = false
            }
            Act::ResetUpgrades => {
                self.simulation = upgrades::Simulation::default();
                save = false
            }
            Act::Plan(i) => {
                self.s.select(&self.db, self.s.hero.clone(), Some(i));
                self.v.effects.clear();
                self.scroll = ScrollHandle::new();
            }
            Act::Effects(i, visible) => {
                if !self.v.effects.remove(&i) {
                    self.v.effects.insert(i);
                    self.s.runs.entry(pid).or_default().open.insert(i);
                    self.scroll.scroll_to_top_of_item(visible);
                }
            }
            Act::Locate(i) => {
                let r = self.s.runs.entry(pid).or_default();
                r.short = false;
                r.open.insert(i);
                self.scroll.scroll_to_top_of_item(i);
            }
            Act::Expand(i) => {
                let a = &mut self.s.runs.entry(pid).or_default().open;
                if a.remove(&i) {
                    self.v.effects.remove(&i);
                } else {
                    a.insert(i);
                }
            }
            Act::All(on) => {
                if on {
                    self.s.expand_plan(&self.db);
                } else {
                    self.s.runs.entry(pid).or_default().open.clear();
                    self.v.effects.clear();
                }
                self.scroll = ScrollHandle::new();
            }
            Act::Toggle(part) => part.toggle(self.s.runs.entry(pid).or_default()),
            Act::Variant(k, v) => {
                self.s.runs.entry(pid).or_default().routes.insert(k, v);
            }
            Act::Short => {
                let r = self.s.runs.entry(pid).or_default();
                r.short = !r.short
            }
            Act::Mark(k) => {
                if !self.s.collected.remove(&k) {
                    self.s.collected.insert(k);
                }
            }
        }
        if save {
            self.save()
        }
        cx.notify();
    }
    fn icon(&self, k: &str, height: f32) -> Div {
        let width = height
            * if self.db.heroes.contains_key(k) {
                1.78
            } else {
                1.35
            };
        div()
            .w(px(width))
            .h(px(height))
            .flex_none()
            .bg(rgb(BG))
            .rounded_md()
            .overflow_hidden()
            .child(
                img(format!("icons/{k}.png"))
                    .size_full()
                    .object_fit(ObjectFit::Cover),
            )
    }
    fn head(&self, s: impl Into<SharedString>, hint: impl Into<SharedString>) -> Div {
        row()
            .flex_none()
            .mb_1()
            .child(bold(s, 23.))
            .child(muted(hint))
    }
    fn filters(&self, labels: &[&str], cx: &Context<Self>) -> Div {
        row().flex_none().flex_wrap().children(
            labels
                .iter()
                .enumerate()
                .map(|(i, s)| button(s.to_string(), Act::Filter(i), i == self.v.filter, cx)),
        )
    }
    fn surface(&self) -> Stateful<Div> {
        col()
            .id("body-scroll")
            .track_scroll(&self.scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .pr_2()
            .pb_4()
            .gap_3()
    }
    fn sidebar(&self, narrow: bool, cx: &Context<Self>) -> Div {
        let mut nav = col()
            .flex_none()
            .w(px(if narrow { 144. } else { 158. }))
            .h_full()
            .bg(rgb(SIDEBAR))
            .border_r_1()
            .border_color(rgb(LINE))
            .px_2()
            .py_5()
            .gap_1()
            .child(
                tap(
                    row()
                        .pl_1()
                        .pb_3()
                        .rounded_md()
                        .child(img("icons/miluan.png").size(px(if narrow { 26. } else { 30. })))
                        .child(
                            txt("奇境手册", GOLD, if narrow { 18. } else { 20. })
                                .font_weight(FontWeight::BOLD),
                        ),
                    Act::CheckUpdate,
                    cx,
                )
                .tooltip(|w, cx| {
                    gpui_component::tooltip::Tooltip::new(concat!(
                        "奇境手册 v",
                        env!("CARGO_PKG_VERSION"),
                        " · 检查更新"
                    ))
                    .build(w, cx)
                }),
            );
        for tab in [
            Tab::Play,
            Tab::Items,
            Tab::Souvenirs,
            Tab::Augments,
            Tab::Tree,
            Tab::Book,
            Tab::Calc,
        ] {
            let selected = tab == self.v.tab;
            nav = nav.child(tap(
                row()
                    .rounded_md()
                    .px_3()
                    .py(px(7.))
                    .bg(rgb(if selected { GREEN } else { SIDEBAR }))
                    .child(txt(tab.title(), if selected { TEAL } else { FG }, 15.)),
                Act::Go(tab),
                cx,
            ));
        }
        let (label, version) = match &self.update_state {
            UpdateState::Idle => ("检查更新", env!("CARGO_PKG_VERSION")),
            UpdateState::Checking => ("检查中…", env!("CARGO_PKG_VERSION")),
            UpdateState::Downloading(version) => ("下载中…", version.as_str()),
            UpdateState::Installed(version) => ("已安装", version.as_str()),
        };
        nav.child(fill()).child(
            tap(
                row()
                    .flex_none()
                    .justify_between()
                    .gap_1()
                    .px_2()
                    .py_2()
                    .rounded_md()
                    .bg(rgb(PANEL))
                    .border_1()
                    .border_color(rgb(LINE))
                    .child(txt(label, TEAL, 14.))
                    .child(txt(format!("v{version}"), DIM, 12.)),
                Act::CheckUpdate,
                cx,
            )
            .tooltip(|w, cx| {
                gpui_component::tooltip::Tooltip::new("检查并安装新版，下一次打开生效").build(w, cx)
            }),
        )
    }
}
impl Render for Desk {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        SEQ.with(|x| x.set(0));
        // SliderState measures the track in the first layout pass.
        if matches!(self.v.tab, Tab::Calc | Tab::Tree) {
            let layout = (self.v.tab, w.viewport_size().width);
            if self.slider_layout != Some(layout) {
                self.slider_layout = Some(layout);
                cx.on_next_frame(w, |_, _, cx| cx.notify());
            }
        }
        let narrow = compact(w);
        let nav = self.sidebar(narrow, cx);
        let quick = self.quick_heroes(w, cx);
        let body = match self.v.tab {
            Tab::Play if self.s.hero.is_empty() => self.roster(narrow, cx),
            Tab::Play => self.play(w, cx),
            Tab::Items | Tab::Souvenirs => self.items(cx),
            Tab::Augments => self.augments(w, cx),
            Tab::Tree => self.tree(w, cx),
            Tab::Book => self.book(cx),
            Tab::Calc => self.calc(),
        };
        row()
            .gap_0()
            .size_full()
            .bg(rgb(BG))
            .text_color(rgb(FG))
            .font_family(if cfg!(target_os = "macos") {
                "PingFang SC"
            } else {
                "Microsoft YaHei UI"
            })
            .child(nav)
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .py_5()
                    .px(px(if narrow { 14. } else { 20. }))
                    .gap_3()
                    .when(!self.notice.is_empty(), |d| {
                        d.child(txt(self.notice.clone(), GOLD, 13.))
                    })
                    .when_some(self.update_notice.as_ref(), |d, message| {
                        d.child(
                            row()
                                .flex_none()
                                .child(txt(message.clone(), TEAL, 14.).flex_1())
                                .child(button("关闭", Act::DismissUpdate, false, cx)),
                        )
                    })
                    .child(body),
            )
            .child(quick)
    }
}
#[cfg(target_os = "macos")]
actions!(miluan, [Quit, Close, Hide, Minimize]);
#[cfg(target_os = "macos")]
fn mac_menu(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-w", Close, None),
        KeyBinding::new("cmd-h", Hide, None),
        KeyBinding::new("cmd-m", Minimize, None),
    ]);
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &Close, cx| cx.quit());
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &Minimize, cx| {
        if let Some(w) = cx.active_window() {
            let _ = w.update(cx, |_, w, _| w.minimize_window());
        }
    });
    cx.set_menus(vec![
        Menu {
            name: "奇境手册".into(),
            items: vec![
                MenuItem::action("隐藏奇境手册", Hide),
                MenuItem::separator(),
                MenuItem::action("退出奇境手册", Quit),
            ],
        },
        Menu {
            name: "窗口".into(),
            items: vec![
                MenuItem::action("最小化", Minimize),
                MenuItem::action("关闭窗口", Close),
            ],
        },
    ]);
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--check-update") {
        match updater::check_only() {
            Ok(version) => println!("v{version}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return;
    }
    let _ = fs::create_dir_all(storage());
    let log = storage().join("miluan-error.log");
    std::panic::set_hook(Box::new(move |info| {
        let _ = fs::write(&log, info.to_string());
    }));
    if let Some(action @ ("--update-n5" | "--sync-catalog")) = std::env::args().nth(1).as_deref() {
        match updates::refresh(&storage(), action == "--sync-catalog") {
            Ok((_, message)) => println!("{message}"),
            Err(e) => {
                eprintln!("{e}");
                let _ = fs::write(storage().join("miluan-error.log"), &e);
                std::process::exit(1);
            }
        }
        return;
    }
    let db = updates::load(&storage()).unwrap_or_else(|e| {
        eprintln!("无法载入图鉴数据 · {e}");
        let _ = fs::write(storage().join("miluan-error.log"), &e);
        std::process::exit(1)
    });
    if std::env::args().any(|a| a == "--check-data") {
        if let Err(e) = updates::check_assets(&db) {
            eprintln!("资源检查失败 · {e}");
            std::process::exit(1)
        }
        return;
    }
    let dev = std::env::args().any(|a| a == "--dev");
    let auto_update = !dev
        && updater::supported()
        && std::env::var_os("MILUAN_NO_UPDATE").is_none()
        && !std::env::args().any(|a| a == "--no-update");
    let title = if dev {
        "奇境手册 · 开发版"
    } else {
        "奇境手册 · 迷乱奇境"
    };
    let app = Application::new().with_assets(assets::Icons);
    app.run(move |cx| {
        gpui_component::init(cx);
        #[cfg(target_os = "macos")]
        mac_menu(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        let mut initial = size(px(1320.), px(860.));
        if let Some(display) = cx.primary_display() {
            let available = display.bounds().size;
            initial.width = initial
                .width
                .min((available.width - px(42.)).max(px(1020.)));
            initial.height = initial
                .height
                .min((available.height - px(118.)).max(px(700.)));
        }
        let b = Bounds::centered(None, initial, cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(b)),
                window_min_size: Some(size(px(1020.), px(700.))),
                titlebar: Some(TitlebarOptions {
                    title: Some(title.into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |w, cx| {
                w.set_window_title(title);
                let v = cx.new(|cx| {
                    let mut desk = Desk::new(db, w, cx);
                    if auto_update {
                        desk.check_update(false, cx);
                    }
                    desk
                });
                cx.new(|cx| Root::new(v, w, cx))
            },
        )
        .unwrap();
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit()
            }
        })
        .detach();
        cx.activate(true);
    });
}
