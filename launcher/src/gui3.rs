//! A139: the Launcher 3.0 parts of the window: the top bar, the Servers page (with Quick Join), the Host form's
//! server-list entry and presets, and Settings > Themes. The look and the building blocks are gui.rs's.

use super::*;
use revived_launcher::servers::{self, lobby, Listed, Source};
use revived_launcher::{host::Preset, theme};
use std::net::SocketAddr;

/// What the Servers page remembers between frames.
#[derive(Default)]
pub(super) struct ServersPage {
    pub list: servers::ServerList,
    /// 0 All, 1 Favourites, 2 Recent, 3 On my network.
    pub tab: u8,
    pub search: String,
    pub selected: Option<SocketAddr>,
    pub quick: bool,
    pub code: String,
    pub address: String,
    pub preset_name: String,
    pub note: Option<(Color32, String)>,
}

const PVP_RULES: [&str; 4] = ["off", "opt-in", "on", "teams"];

fn players_bar(ui: &mut Ui, players: u8, max: u8, width: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 6.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(3), LINE());
    let f = if max == 0 { 0.0 } else { (players as f32 / max as f32).clamp(0.0, 1.0) };
    let mut fill = rect;
    fill.set_width(rect.width() * f);
    p.rect_filled(fill, CornerRadius::same(3), ACCENT_TEXT());
}

fn ping_color(ms: Option<u32>) -> Color32 {
    match ms {
        Some(m) if m <= 60 => GOOD(),
        Some(m) if m <= 150 => WARN(),
        Some(_) => BAD(),
        None => FAINT(),
    }
}

impl App {
    pub(super) fn mod_version(&self) -> [u16; 3] {
        let v = self.dll.as_ref().and_then(|d| d.file_name()).map(|n| join::dll_version(&n.to_string_lossy())).unwrap_or_default();
        [v.first().copied().unwrap_or(0) as u16, v.get(1).copied().unwrap_or(0) as u16, v.get(2).copied().unwrap_or(0) as u16]
    }

    /// Across the top of every page: servers up, players online, the launcher's and the mod's versions.
    pub(super) fn top_bar(&mut self, ui: &mut Ui) {
        let (up, players) = self.servers.list.totals();
        let [a, b, c] = self.mod_version();
        ui.horizontal(|ui| {
            ui.label(strong(format!("{up}"), 14.0, ACCENT_TEXT()));
            ui.label(text(if up == 1 { "server up" } else { "servers up" }, 14.0, MUTED()));
            ui.add_space(14.0);
            ui.label(strong(format!("{players}"), 14.0, ACCENT_TEXT()));
            ui.label(text(if players == 1 { "player online" } else { "players online" }, 14.0, MUTED()));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let m = if a == 0 && b == 0 && c == 0 { "not found".to_string() } else { format!("{a}.{b}.{c}") };
                ui.label(text(format!("Mod {m}"), 13.5, SILVER()));
                ui.label(text("·", 13.5, FAINT()));
                ui.label(text(format!("Launcher {}", revived_launcher::VERSION), 13.5, SILVER()));
            });
        });
    }

    fn server_targets(&self) -> Vec<(String, u16, Source)> {
        let mut t: Vec<(String, u16, Source)> = self.s.favourites.iter().map(|r| (r.host.clone(), r.port, Source::Favourite)).collect();
        for r in &self.s.recent {
            if !t.iter().any(|(h, p, _)| *h == r.host && *p == r.port) {
                t.push((r.host.clone(), r.port, Source::Recent));
            }
        }
        if self.server.is_some() {
            let h = if self.server_bind.is_empty() || self.server_bind == "0.0.0.0" { "127.0.0.1".to_string() } else { self.server_bind.clone() };
            if !t.iter().any(|(x, p, _)| *x == h && *p == self.s.hosting.port) {
                t.push((h, self.s.hosting.port, Source::Recent));
            }
        }
        t
    }

    /// Asks every known server (and the local networks) for its status every 30 s while the launcher is open.
    pub(super) fn servers_tick(&mut self, ctx: &egui::Context) {
        if self.servers.list.poll() {
            ctx.request_repaint();
        }
        if !self.servers.list.busy() && self.servers.list.updated.is_none_or(|t| t.elapsed() >= Duration::from_secs(30)) {
            let targets = self.server_targets();
            self.servers.list.refresh(targets, Some(join::DEFAULT_PORT));
        }
        if self.servers.list.busy() {
            ctx.request_repaint_after(Duration::from_millis(250));
        } else {
            ctx.request_repaint_after(Duration::from_secs(1));
        }
    }

    fn is_favourite(&self, host: &str, port: u16) -> bool {
        self.s.favourites.iter().any(|f| f.host == host && f.port == port)
    }

    fn toggle_favourite(&mut self, host: &str, port: u16, label: &str) {
        if let Some(i) = self.s.favourites.iter().position(|f| f.host == host && f.port == port) {
            self.s.favourites.remove(i);
        } else {
            self.s.favourites.insert(0, config::Recent { host: host.into(), port, label: label.into() });
        }
    }

    /// JOIN: the server goes into Play's address and the player lands on Play with LAUNCH ready.
    fn join_server(&mut self, host: &str, port: u16, name: &str) {
        self.s.host = host.to_string();
        self.s.port = port;
        self.s.remember(host, port);
        self.notes = vec![(GOOD(), format!("Ready to join {name}: press LAUNCH (type the password first if it has one)."))];
        self.page = Page::Play;
    }

    pub(super) fn servers_page(&mut self, ui: &mut Ui) {
        self.page_frame(ui, |app, ui| app.servers_body(ui));
    }

    fn servers_body(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            title(ui, if self.servers.quick { "Quick Join" } else { "Servers" });
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let label = if self.servers.quick { "Back to the list" } else { "QUICK JOIN" };
                if sized_button(ui, label, 170.0, true, !self.servers.quick).clicked() {
                    self.servers.quick = !self.servers.quick;
                }
            });
        });
        if self.servers.quick {
            self.quick_body(ui);
            return;
        }
        ui.label(text(
            "Your favourite and recent servers, and every server on your network or VPN. Public servers and join codes come with the list and code services (Phase 2, not running yet).",
            14.5,
            MUTED(),
        ));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            for (i, name) in ["All", "Favourites", "Recent", "On my network"].iter().enumerate() {
                if segment(ui, self.servers.tab == i as u8, name).clicked() {
                    self.servers.tab = i as u8;
                }
            }
            ui.add_space(8.0);
            field(ui, &mut self.servers.search, ui.available_width(), "Search name, tag or player", false);
        });
        ui.add_space(6.0);
        let q = self.servers.search.to_lowercase();
        let shown: Vec<Listed> = self
            .servers
            .list
            .entries
            .iter()
            .filter(|l| match self.servers.tab {
                1 => self.is_favourite(&l.host, l.port),
                2 => l.source == Source::Recent,
                3 => l.source == Source::Network,
                _ => true,
            })
            .filter(|l| {
                q.is_empty()
                    || l.host.to_lowercase().contains(&q)
                    || l.info.as_ref().is_some_and(|i| {
                        i.name.to_lowercase().contains(&q) || i.tags.iter().any(|t| t.to_lowercase().contains(&q)) || i.player_names.iter().any(|p| p.to_lowercase().contains(&q))
                    })
            })
            .cloned()
            .collect();
        card(ui, |ui| {
            egui::Grid::new("servers").num_columns(7).spacing([18.0, 10.0]).striped(false).show(ui, |ui| {
                for h in ["", "Name", "Tags", "Players", "Ping", "Up for", "Version"] {
                    ui.label(text(h, 13.0, FAINT()));
                }
                ui.end_row();
                if shown.is_empty() {
                    ui.label("");
                    ui.label(text(
                        if self.servers.list.updated.is_none() { "Looking for servers..." } else { "No servers here. Join one by address below, or host one." },
                        14.5,
                        MUTED(),
                    ));
                    ui.end_row();
                }
                for l in &shown {
                    let fav = self.is_favourite(&l.host, l.port);
                    let star = ui.add(egui::Label::new(text(if fav { "★" } else { "☆" }, 17.0, if fav { NEON() } else { FAINT() })).sense(Sense::click()));
                    if star.on_hover_text("Favourite").clicked() {
                        let label = l.info.as_ref().map(|i| i.name.clone()).unwrap_or_default();
                        self.toggle_favourite(&l.host, l.port, &label);
                    }
                    let sel = self.servers.selected == Some(l.addr);
                    let (name, color) = match &l.info {
                        Some(i) => (format!("{}{}", if i.password { "🔒 " } else { "" }, i.name), if sel { ACCENT_TEXT() } else { INK() }),
                        None => (format!("{}:{}  (not answering)", l.host, l.port), FAINT()),
                    };
                    if ui.add(egui::Label::new(strong(name, 15.0, color)).sense(Sense::click())).clicked() {
                        self.servers.selected = Some(l.addr);
                    }
                    match &l.info {
                        Some(i) => {
                            ui.label(text(i.tags.join(" · "), 13.5, MUTED()));
                            ui.vertical(|ui| {
                                ui.label(text(format!("{} / {}", i.players, i.max_players), 13.5, SILVER()));
                                players_bar(ui, i.players, i.max_players, 80.0);
                            });
                            ui.label(text(l.ping_ms.map_or("?".into(), |p| format!("{p} ms")), 13.5, ping_color(l.ping_ms)));
                            ui.label(text(servers::uptime(i.uptime_s), 13.5, MUTED()));
                            let v = i.version;
                            let ours = self.mod_version();
                            let same = (v[0], v[1]) == (ours[0], ours[1]);
                            ui.label(text(format!("{}.{}.{}", v[0], v[1], v[2]), 13.5, if same { SILVER() } else { WARN() }));
                        }
                        None => {
                            for _ in 0..5 {
                                ui.label("");
                            }
                        }
                    }
                    ui.end_row();
                }
            });
        });
        ui.horizontal(|ui| {
            if button(ui, "Refresh").clicked() && !self.servers.list.busy() {
                let targets = self.server_targets();
                self.servers.list.refresh(targets, Some(join::DEFAULT_PORT));
            }
            let when = match self.servers.list.updated {
                _ if self.servers.list.busy() => "asking the servers...".to_string(),
                Some(t) => format!("updated {} s ago, again every 30 s", t.elapsed().as_secs()),
                None => "not asked yet".into(),
            };
            ui.label(text(when, 13.5, FAINT()));
        });
        if let Some(l) = self.servers.selected.and_then(|a| self.servers.list.entries.iter().find(|l| l.addr == a)).cloned() {
            self.server_details(ui, &l);
        }
        section(ui, "Join another way", "");
        card(ui, |ui| {
            row(ui, "Join code", "Codes come with the code service (Phase 2, step P2.4); not running yet.", |ui| {
                ui.add_enabled_ui(false, |ui| {
                    field(ui, &mut self.servers.code, ui.available_width(), "e.g. VICE-7Q4K", false);
                });
            });
            row(ui, "Address", "host or host:port, e.g. 26.12.34.56 (a VPN address) or 26.12.34.56:7777.", |ui| {
                ui.horizontal(|ui| {
                    field(ui, &mut self.servers.address, ui.available_width() - 90.0, "26.x.x.x", false);
                    if button(ui, "Join").clicked() {
                        let a = self.servers.address.trim().to_string();
                        let (h, p) = match a.rsplit_once(':') {
                            Some((h, p)) if p.parse::<u16>().is_ok() => (h.to_string(), p.parse().unwrap_or(join::DEFAULT_PORT)),
                            _ => (a.clone(), join::DEFAULT_PORT),
                        };
                        if h.is_empty() {
                            self.servers.note = Some((WARN(), "Type the server's address first.".into()));
                        } else {
                            self.join_server(&h, p, &h);
                        }
                    }
                });
            });
        });
        if let Some((c, n)) = &self.servers.note {
            status_line(ui, *c, n);
        }
    }

    fn server_details(&mut self, ui: &mut Ui, l: &Listed) {
        let Some(i) = l.info.clone() else { return };
        section(ui, &i.name, &i.description);
        card(ui, |ui| {
            let ours = self.mod_version();
            let fits = (i.version[0], i.version[1]) == (ours[0], ours[1]);
            row(ui, "Server", "", |ui| {
                ui.label(text(format!("{}:{}  ·  {}", l.host, l.port, lobby::name(i.lobby)), 14.5, SILVER()));
            });
            row(ui, "Ping", "", |ui| {
                let range = match (l.ping_low, l.ping_high) {
                    (Some(a), Some(b)) if a != b => format!("  (lowest {a}, highest {b})"),
                    _ => String::new(),
                };
                ui.label(text(format!("{}{range}", l.ping_ms.map_or("?".into(), |p| format!("{p} ms"))), 14.5, ping_color(l.ping_ms)));
            });
            row(ui, "Game rules", "", |ui| {
                let pvp = PVP_RULES.get(i.pvp as usize).copied().unwrap_or("?");
                ui.label(text(format!("PvP {pvp}  ·  world sync {}  ·  {}", if i.ambient { "on" } else { "off" }, if i.password { "password" } else { "no password" }), 14.5, SILVER()));
            });
            row(ui, "Up for", "", |ui| {
                ui.label(text(servers::uptime(i.uptime_s), 14.5, SILVER()));
            });
            row(ui, "Players", "", |ui| {
                let names = if i.player_names.is_empty() { "nobody yet".to_string() } else { i.player_names.join(", ") };
                ui.label(text(format!("{} of {}: {names}", i.players, i.max_players), 14.5, SILVER()));
            });
            row(ui, "Version", "", |ui| {
                let v = format!("{}.{}.{}", i.version[0], i.version[1], i.version[2]);
                if fits {
                    status_line(ui, GOOD(), &format!("{v}: your mod can join"));
                } else {
                    status_line(ui, WARN(), &format!("{v}: your mod is {}.{}.{}; update first", ours[0], ours[1], ours[2]));
                }
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if big_button(ui, "JOIN", fits && i.players < i.max_players, true).clicked() {
                    self.join_server(&l.host, l.port, &i.name);
                }
                let fav = self.is_favourite(&l.host, l.port);
                if button(ui, if fav { "Unfavourite" } else { "Favourite" }).clicked() {
                    self.toggle_favourite(&l.host, l.port, &i.name);
                }
                if button(ui, "Copy address").clicked() {
                    ui.ctx().copy_text(format!("{}:{}", l.host, l.port));
                    self.servers.note = Some((GOOD(), "Address copied.".into()));
                }
            });
        });
    }

    fn quick_body(&mut self, ui: &mut Ui) {
        ui.label(text("The best servers for you right now, by your limits. Pick one or change the limits.", 14.5, MUTED()));
        card(ui, |ui| {
            row(ui, "Highest ping", "", |ui| {
                ui.add(egui::Slider::new(&mut self.s.quick.max_ping_ms, 20..=400).suffix(" ms"));
            });
            row(ui, "Players already in", "At least this many.", |ui| {
                ui.add(egui::Slider::new(&mut self.s.quick.min_players, 0..=15));
            });
            row(ui, "Only", "", |ui| {
                ui.vertical(|ui| {
                    ui.checkbox(&mut self.s.quick.same_version_only, text("my mod version", 15.0, INK()));
                    ui.checkbox(&mut self.s.quick.no_password, text("no password", 15.0, INK()));
                });
            });
        });
        let picks: Vec<(Listed, String)> = servers::quick_join(&self.servers.list.entries, &self.s.quick, self.mod_version())
            .into_iter()
            .take(5)
            .map(|(l, why)| (l.clone(), why))
            .collect();
        section(ui, "Best matches", "");
        card(ui, |ui| {
            if picks.is_empty() {
                ui.label(text("Nothing fits these limits. Raise the ping limit or lower the players.", 14.5, MUTED()));
            }
            for (k, (l, why)) in picks.iter().enumerate() {
                ui.horizontal(|ui| {
                    let name = l.info.as_ref().map(|i| i.name.clone()).unwrap_or_default();
                    ui.label(strong(format!("{}. {name}", k + 1), 15.5, INK()));
                    ui.label(text(why, 14.0, MUTED()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if sized_button(ui, "JOIN", 110.0, true, k == 0).clicked() {
                            self.join_server(&l.host, l.port, &name);
                        }
                    });
                });
            }
        });
    }

    /// Host page: how the server shows in lists, and saved forms.
    pub(super) fn host_listing(&mut self, ui: &mut Ui, running: bool) {
        section(ui, "Server list entry", "How your server shows on everyone's Servers page.");
        card(ui, |ui| {
            ui.add_enabled_ui(!running, |ui| {
                row(ui, "Server name", "Up to 48 characters.", |ui| {
                    field(ui, &mut self.s.hosting.name, ui.available_width(), "My ReVIvedMP server", false);
                });
                row(ui, "Description", "Up to 200 characters.", |ui| {
                    field(ui, &mut self.s.hosting.description, ui.available_width(), "What players can expect", false);
                });
                row(ui, "Tags", "Your own words, up to 5, comma-separated (20 characters each).", |ui| {
                    field(ui, &mut self.s.hosting.tags, ui.available_width(), "freeroam, pvp, chill", false);
                });
                row(ui, "Lobby type", "Local / VPN: by address on your network or VPN. Private (code) and Public (listed) come with the code and list services.", |ui| {
                    ui.horizontal(|ui| {
                        if segment(ui, self.s.hosting.lobby == "local", "Local / VPN").clicked() {
                            self.s.hosting.lobby = "local".into();
                        }
                        ui.add_enabled_ui(false, |ui| {
                            segment(ui, false, "Private");
                            segment(ui, false, "Public");
                        });
                    });
                });
                row(ui, "PvP", "Off: nobody can hurt another player. Opt-in: everyone starts passive. On: everyone starts with PvP (/passive to opt out). Teams: no hurting your own team.", |ui| {
                    ui.horizontal(|ui| {
                        for (rule, label) in [("off", "Off"), ("opt-in", "Opt-in"), ("on", "On"), ("teams", "Teams")] {
                            if segment(ui, self.s.hosting.pvp == rule, label).clicked() {
                                self.s.hosting.pvp = rule.into();
                            }
                        }
                    });
                });
            });
            // The entry as others will see it.
            ui.add_space(6.0);
            let h = &self.s.hosting;
            let name = if h.name.trim().is_empty() { "ReVIvedMP server".to_string() } else { revived_proto::info::clean(&h.name, revived_proto::info::MAX_SERVER_NAME) };
            let tags = host::tags(&h.tags).join(" · ");
            egui::Frame::NONE.fill(FIELD()).stroke(Stroke::new(1.0, EDGE())).corner_radius(CornerRadius::same(4)).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(text("Preview", 12.5, FAINT()));
                ui.horizontal(|ui| {
                    ui.label(strong(format!("{}{name}", if h.password.is_empty() { "" } else { "🔒 " }), 15.5, INK()));
                    ui.label(text(tags, 13.5, MUTED()));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(text(format!("0 / {}  ·  PvP {}", h.max_players, h.pvp), 13.5, SILVER()));
                    });
                });
                if !h.description.trim().is_empty() {
                    ui.label(text(revived_proto::info::clean(&h.description, revived_proto::info::MAX_DESCRIPTION), 13.5, MUTED()));
                }
            });
        });
        section(ui, "Presets", "Save this form and load it later. The password is never saved.");
        card(ui, |ui| {
            ui.add_enabled_ui(!running, |ui| {
                ui.horizontal(|ui| {
                    let mut all: Vec<Preset> = host::builtin_presets(&self.s.hosting);
                    all.extend(self.s.host_presets.iter().cloned());
                    egui::ComboBox::from_id_salt("presets").width(260.0).selected_text(text("Load preset", 15.0, INK())).show_ui(ui, |ui| {
                        for p in &all {
                            if ui.selectable_label(false, &p.name).clicked() {
                                let keep = (self.s.hosting.bind.clone(), self.s.hosting.port, self.s.hosting.password.clone());
                                self.s.hosting = p.settings.clone();
                                (self.s.hosting.bind, self.s.hosting.port, self.s.hosting.password) = keep;
                                self.servers.note = None;
                            }
                        }
                    });
                    ui.add_space(12.0);
                    field(ui, &mut self.servers.preset_name, 220.0, "Preset name", false);
                    if button(ui, "Save as preset").clicked() {
                        let name = self.servers.preset_name.trim().to_string();
                        if !name.is_empty() {
                            let mut settings = self.s.hosting.clone();
                            settings.password.clear();
                            self.s.host_presets.retain(|p| p.name != name);
                            self.s.host_presets.push(Preset { name, settings });
                            self.servers.preset_name.clear();
                        }
                    }
                });
            });
        });
    }

    pub(super) fn settings_page(&mut self, ui: &mut Ui) {
        self.page_frame(ui, |app, ui| app.settings_body(ui));
    }

    fn settings_body(&mut self, ui: &mut Ui) {
        title(ui, "Settings");
        section(ui, "Themes", "Applied at once.");
        let current = theme::current_name();
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            for (name, label, p) in theme::THEMES {
                let (rect, resp) = ui.allocate_exact_size(egui::vec2(200.0, 150.0), Sense::click());
                let painter = ui.painter();
                let c = |v: [u8; 3]| Color32::from_rgb(v[0], v[1], v[2]);
                let on = name == current;
                painter.rect_filled(rect, CornerRadius::same(6), CARD());
                painter.rect_stroke(rect, CornerRadius::same(6), Stroke::new(if on { 2.0 } else { 1.0 }, if on { ACCENT_TEXT() } else if resp.hovered() { ACCENT() } else { LINE() }), StrokeKind::Inside);
                // A small window in the theme's colours: page, a card with text lines, a main button.
                let win = egui::Rect::from_min_size(rect.min + egui::vec2(12.0, 12.0), egui::vec2(176.0, 94.0));
                painter.rect_filled(win, CornerRadius::same(4), c(p.page));
                let side = egui::Rect::from_min_size(win.min, egui::vec2(38.0, win.height()));
                painter.rect_filled(side, CornerRadius::same(4), c(p.card));
                painter.rect_filled(egui::Rect::from_min_size(side.min + egui::vec2(8.0, 12.0), egui::vec2(22.0, 5.0)), CornerRadius::same(2), c(p.neon));
                let cardr = egui::Rect::from_min_size(win.min + egui::vec2(48.0, 10.0), egui::vec2(118.0, 48.0));
                painter.rect_filled(cardr, CornerRadius::same(3), c(p.card));
                painter.rect_stroke(cardr, CornerRadius::same(3), Stroke::new(1.0, c(p.line)), StrokeKind::Inside);
                painter.rect_filled(egui::Rect::from_min_size(cardr.min + egui::vec2(8.0, 10.0), egui::vec2(70.0, 5.0)), CornerRadius::same(2), c(p.ink));
                painter.rect_filled(egui::Rect::from_min_size(cardr.min + egui::vec2(8.0, 22.0), egui::vec2(96.0, 4.0)), CornerRadius::same(2), c(p.muted));
                painter.rect_filled(egui::Rect::from_min_size(cardr.min + egui::vec2(8.0, 32.0), egui::vec2(50.0, 4.0)), CornerRadius::same(2), c(p.accent_text));
                painter.rect_filled(egui::Rect::from_min_size(win.min + egui::vec2(48.0, 66.0), egui::vec2(60.0, 18.0)), CornerRadius::same(3), c(p.fill));
                painter.text(rect.left_bottom() + egui::vec2(14.0, -22.0), Align2::LEFT_CENTER, label, FontId::new(15.5, semibold()), if on { INK() } else { SILVER() });
                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    chosen = Some(name);
                }
                ui.add_space(6.0);
            }
        });
        if let Some(name) = chosen {
            self.s.theme = name.to_string();
            theme::set(name);
            apply_style(ui.ctx());
        }
    }
}
