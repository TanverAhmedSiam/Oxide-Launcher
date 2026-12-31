//! The account manager window and the versions / modpacks manager screen.
//! These are more `impl App` methods; they live here to keep main.rs smaller.
use crate::theme::{self, ic};
use crate::{open_folder, App, Busy, Kind, Msg, View};
use eframe::egui;
use rmcl::engine::{
    accounts,
    config::{Account, AccountKind},
    installed, modpack,
    loaders::{self, Loader},
};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Default)]
pub struct ManageState {
    /// Folder sizes in bytes: id -> (version files, game folder). Modpacks use "pack:<folder>".
    pub(crate) sizes: HashMap<String, (u64, u64)>,
    /// A version waiting for "are you sure?".
    pub(crate) confirm: Option<String>,
    pub(crate) confirm_pack: Option<usize>,
}

fn fmt_size(b: u64) -> String {
    if b >= 1 << 30 {
        format!("{:.1} GB", b as f64 / (1u64 << 30) as f64)
    } else if b >= 1 << 20 {
        format!("{:.0} MB", b as f64 / (1u64 << 20) as f64)
    } else if b >= 1 << 10 {
        format!("{:.0} KB", b as f64 / 1024.0)
    } else {
        format!("{b} B")
    }
}

impl App {
    /// The game folder of what is selected (a modpack has its own folder).
    pub(crate) fn instance_dir(&self) -> PathBuf {
        if let Some(f) = &self.pack {
            return self.paths.instances_dir.join(f);
        }
        match self.target_id() {
            Some(id) => self.paths.instance(&id),
            None => self.paths.instances_dir.clone(),
        }
    }

    // ---------------- accounts ----------------

    /// Create, use, rename and delete accounts.
    pub(crate) fn ui_accounts(&mut self, ctx: &egui::Context) {
        if !self.show_add {
            return;
        }
        let p = theme::palette(ctx.style().visuals.dark_mode);
        enum Act {
            None,
            Use(usize),
            Rename(usize),
            Save(usize),
            CancelRename,
            AskDelete(usize),
            Delete(usize),
            CancelDelete,
            Create,
        }
        let mut act = Act::None;
        let mut open = true;
        egui::Window::new(if self.play_after_account { "Create an account to play" } else { "Accounts" })
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .default_width(480.0)
            .show(ctx, |ui| {
                // Fixed width. Without it, rows that ask for "all available width" made the window
                // keep growing until it filled the screen.
                ui.set_width(480.0);
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 10.0);
                if self.play_after_account {
                    ui.label(
                        egui::RichText::new("You need an account to play. Create one and the game will start.")
                            .color(p.warn),
                    );
                }
                theme::section(ui, ic::USER, "Your accounts");
                if self.cfg.accounts.is_empty() {
                    theme::muted(ui, "No accounts yet. Create one below.");
                }
                egui::ScrollArea::vertical().max_height(250.0).auto_shrink([false, true]).show(ui, |ui| {
                    for (i, a) in self.cfg.accounts.iter().enumerate() {
                        let selected = i == self.cfg.selected_account;
                        theme::card_with(ui, selected, |ui| {
                            ui.horizontal(|ui| {
                                theme::avatar(ui, &a.username, 34.0);
                                let renaming = matches!(&self.acc_rename, Some((idx, _)) if *idx == i);
                                if renaming {
                                    if let Some((_, text)) = &mut self.acc_rename {
                                        ui.add(egui::TextEdit::singleline(text).desired_width(150.0));
                                    }
                                    if ui.add(theme::accent_btn(&p, &format!("{}  Save", ic::CHECK))).clicked() {
                                        act = Act::Save(i);
                                    }
                                    if ui.button(ic::X).clicked() {
                                        act = Act::CancelRename;
                                    }
                                } else {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(egui::RichText::new(&a.username).strong());
                                        theme::muted(ui, if selected { "In use" } else { "Password-free account" });
                                    });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        if self.acc_delete == Some(i) {
                                            if ui.add(theme::danger_btn(&p, "Delete")).clicked() {
                                                act = Act::Delete(i);
                                            }
                                            if ui.button("Keep").clicked() {
                                                act = Act::CancelDelete;
                                            }
                                            ui.label(egui::RichText::new("Delete this account?").color(p.danger));
                                        } else {
                                            if ui
                                                .add(theme::danger_btn(&p, ic::TRASH))
                                                .on_hover_text("Delete")
                                                .clicked()
                                            {
                                                act = Act::AskDelete(i);
                                            }
                                            if ui.button(ic::PENCIL_SIMPLE).on_hover_text("Rename").clicked() {
                                                act = Act::Rename(i);
                                            }
                                            if !selected && ui.add(theme::accent_btn(&p, "Use")).clicked() {
                                                act = Act::Use(i);
                                            }
                                        }
                                    });
                                }
                            });
                        });
                    }
                });
                if self.acc_rename.is_some() {
                    theme::muted(
                        ui,
                        "Renaming changes your player ID, so singleplayer worlds treat you as a new player.",
                    );
                }

                ui.separator();
                theme::section(ui, ic::USER_PLUS, "Create a new account");
                theme::muted(ui, "Just choose a name: 3-16 letters, digits or underscores.");
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let create = ui.add(theme::accent_btn(&p, &format!("{}  Create", ic::CHECK))).clicked();
                        let te = ui.add(
                            egui::TextEdit::singleline(&mut self.new_name)
                                .hint_text("Username")
                                .desired_width(ui.available_width()),
                        );
                        let enter = te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        if create || enter {
                            act = Act::Create;
                        }
                    });
                });
                if !self.add_err.is_empty() {
                    ui.colored_label(p.danger, &self.add_err);
                }
                ui.add_enabled(
                    false,
                    egui::Button::new(format!("{}  Microsoft account (coming soon)", ic::USER))
                        .min_size(egui::vec2(ui.available_width(), 34.0)),
                );
            });

        match act {
            Act::None => {}
            Act::Use(i) => {
                self.cfg.selected_account = i;
                self.save_cfg();
            }
            Act::Rename(i) => {
                self.acc_rename = Some((i, self.cfg.accounts[i].username.clone()));
                self.acc_delete = None;
                self.add_err.clear();
            }
            Act::CancelRename => {
                self.acc_rename = None;
                self.add_err.clear();
            }
            Act::Save(i) => {
                if let Some((_, name)) = self.acc_rename.clone() {
                    let name = name.trim().to_string();
                    match accounts::validate_username(&name) {
                        Err(e) => self.add_err = e.to_string(),
                        Ok(()) if self.cfg.accounts.iter().enumerate().any(|(j, a)| j != i && a.username == name) => {
                            self.add_err = "Another account already has that name".into();
                        }
                        Ok(()) => {
                            self.cfg.accounts[i].username = name;
                            self.acc_rename = None;
                            self.add_err.clear();
                            self.save_cfg();
                        }
                    }
                }
            }
            Act::AskDelete(i) => {
                self.acc_delete = Some(i);
                self.acc_rename = None;
            }
            Act::CancelDelete => self.acc_delete = None,
            Act::Delete(i) => {
                if i < self.cfg.accounts.len() {
                    self.cfg.accounts.remove(i);
                    if self.cfg.selected_account > i {
                        self.cfg.selected_account -= 1;
                    }
                    if self.cfg.selected_account >= self.cfg.accounts.len() {
                        self.cfg.selected_account = self.cfg.accounts.len().saturating_sub(1);
                    }
                    self.save_cfg();
                }
                self.acc_delete = None;
            }
            Act::Create => {
                let name = self.new_name.trim().to_string();
                match accounts::validate_username(&name) {
                    Err(e) => self.add_err = e.to_string(),
                    Ok(()) if self.cfg.accounts.iter().any(|a| a.username == name) => {
                        self.add_err = "That account already exists".into();
                    }
                    Ok(()) => {
                        self.cfg.accounts.push(Account { username: name, kind: AccountKind::Offline });
                        self.cfg.selected_account = self.cfg.accounts.len() - 1;
                        self.save_cfg();
                        self.new_name.clear();
                        self.add_err.clear();
                        if std::mem::take(&mut self.play_after_account) {
                            self.show_add = false;
                            self.start_play(ctx);
                        }
                    }
                }
            }
        }
        if !open {
            self.show_add = false;
            self.play_after_account = false;
            self.acc_rename = None;
            self.acc_delete = None;
            self.new_name.clear();
            self.add_err.clear();
        }
    }

    // ---------------- versions and modpacks ----------------

    pub(crate) fn open_manage(&mut self, ctx: &egui::Context) {
        self.inst = installed::scan(&self.paths);
        self.manage.confirm = None;
        self.manage.confirm_pack = None;
        self.view = View::Manage;
        // Folder sizes can take a moment with big worlds, so count them in the background.
        let paths = self.paths.clone();
        let ids: Vec<String> = self.inst.ids.iter().cloned().collect();
        let packs: Vec<String> = self.cfg.modpacks.iter().map(|m| m.folder.clone()).collect();
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        std::thread::spawn(move || {
            let mut map = HashMap::new();
            for id in ids {
                let sizes = (installed::dir_size(&paths.version_dir(&id)), installed::dir_size(&paths.instance(&id)));
                map.insert(id, sizes);
            }
            for f in packs {
                let size = installed::dir_size(&paths.instances_dir.join(&f));
                map.insert(format!("pack:{f}"), (0, size));
            }
            let _ = tx.send(Msg::Sizes(map));
            ctx.request_repaint();
        });
    }

    /// Select a version (and loader / modpack) on the home screen.
    fn select_profile(&mut self, base: String, kind: &str, loader: Option<Loader>, pack: Option<String>) {
        self.kind = Kind::from_api(kind);
        self.selected = Some(base);
        self.last_selected = self.selected.clone(); // so the loader is not reset
        self.loader = loader;
        self.pack = pack;
    }

    fn delete_profile(&mut self, id: &str, with_data: bool) {
        let mut ids = vec![id.to_string()];
        ids.extend(installed::dependents(&self.inst, id)); // loader profiles built on it
        let mut err = None;
        for d in &ids {
            if let Err(e) = installed::remove_version(&self.paths, d, with_data) {
                err = Some(e.to_string());
            }
            self.manage.sizes.remove(d);
        }
        self.inst = installed::scan(&self.paths);
        // What was selected may be gone now.
        if let Some(t) = self.target_id() {
            if !self.inst.ids.contains(&t) {
                self.loader = None;
                self.pack = None;
            }
        }
        if let Some(sel) = self.selected.clone() {
            if !self.inst.ids.contains(&sel) {
                if let Some(v) = self.inst.versions.first() {
                    self.kind = Kind::from_api(&v.kind);
                    self.selected = Some(v.id.clone());
                } else {
                    self.selected = None;
                }
                self.last_selected = self.selected.clone();
                self.loader = None;
                self.pack = None;
            }
        }
        self.manage.confirm = None;
        self.status = match err {
            Some(e) => format!("Could not remove everything: {e}"),
            None => format!("Removed {id}."),
        };
    }

    fn delete_pack(&mut self, i: usize) {
        if i < self.cfg.modpacks.len() {
            let m = self.cfg.modpacks.remove(i);
            let _ = std::fs::remove_dir_all(self.paths.instances_dir.join(&m.folder));
            if self.pack.as_ref() == Some(&m.folder) {
                self.pack = None;
            }
            if self.cfg.last_pack == m.folder {
                self.cfg.last_pack.clear();
            }
            self.manage.sizes.remove(&format!("pack:{}", m.folder));
            self.save_cfg();
            self.status = format!("Removed the modpack \"{}\".", m.name);
        }
        self.manage.confirm_pack = None;
    }

    pub(crate) fn start_import(&mut self, ctx: &egui::Context, file: PathBuf) {
        let Some(manifest) = self.manifest.clone() else {
            self.status = "Importing needs the version list. Connect to the internet and try again.".into();
            return;
        };
        self.busy = Busy::Installing;
        self.importing = true;
        self.progress = (0, 0);
        self.status = "Reading the modpack…".into();
        let key = {
            let k = self.cfg.curseforge_api_key.trim();
            if k.is_empty() {
                None
            } else {
                Some(k.to_string())
            }
        };
        let (c, p, tx, ctx) = (self.client.clone(), self.paths.clone(), self.tx.clone(), ctx.clone());
        self.rt.spawn(async move {
            let (txp, ctxp) = (tx.clone(), ctx.clone());
            let progress = move |d: usize, t: usize| {
                let _ = txp.send(Msg::Progress(d, t));
                ctxp.request_repaint();
            };
            let (txs, ctxs) = (tx.clone(), ctx.clone());
            let say = move |s: &str| {
                let _ = txs.send(Msg::Status(s.to_string()));
                ctxs.request_repaint();
            };
            let r = modpack::import(&c, &p, key.as_deref(), &manifest, &file, progress, &say)
                .await
                .map_err(|e| format!("{e:#}"));
            let _ = tx.send(Msg::ImportDone(r));
            ctx.request_repaint();
        });
    }

    pub(crate) fn finish_import(&mut self, r: Result<modpack::ImportResult, String>) {
        self.busy = Busy::Idle;
        self.importing = false;
        match r {
            Ok(res) => {
                let note = res.note;
                let m = res.pack;
                self.inst = installed::scan(&self.paths);
                let kind = self
                    .inst
                    .versions
                    .iter()
                    .find(|v| v.id == m.mc)
                    .map(|v| v.kind.clone())
                    .unwrap_or_else(|| "release".to_string());
                let loader = Loader::ALL.iter().copied().find(|l| l.slug() == m.loader);
                self.select_profile(m.mc.clone(), &kind, loader, Some(m.folder.clone()));
                self.status = format!(
                    "Imported \"{}\". Press Play to start it. {}",
                    m.name, note
                );
                self.cfg.modpacks.push(m);
                self.save_cfg();
                self.view = View::Main;
            }
            Err(e) => self.status = format!("Import failed: {e}"),
        }
    }

    pub(crate) fn ui_manage(&mut self, ctx: &egui::Context) {
        let p = theme::palette(ctx.style().visuals.dark_mode);
        enum Act {
            None,
            Use { base: String, kind: String, loader: Option<Loader> },
            Repair { base: String, kind: String, loader: Option<Loader> },
            Folder(PathBuf),
            Ask(String),
            Delete(String, bool),
            Cancel,
            UsePack(usize),
            AskPack(usize),
            DeletePack(usize),
            CancelPack,
            Import,
        }
        struct Row {
            id: String,
            base: String,
            loader: Option<Loader>,
            kind: String,
        }
        let mut rows: Vec<Row> = Vec::new();
        for v in &self.inst.versions {
            rows.push(Row { id: v.id.clone(), base: v.id.clone(), loader: None, kind: v.kind.clone() });
            for l in Loader::ALL {
                let pid = loaders::profile_id(&v.id, Some(l));
                if self.inst.ids.contains(&pid) {
                    rows.push(Row { id: pid, base: v.id.clone(), loader: Some(l), kind: v.kind.clone() });
                }
            }
        }
        let idle = self.busy == Busy::Idle;
        let current = self.target_id();
        let mut act = Act::None;

        egui::TopBottomPanel::top("manage_top")
            .frame(egui::Frame::none().fill(p.bg).inner_margin(egui::Margin::symmetric(18.0, 12.0)))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);
                ui.horizontal(|ui| {
                    if ui.button(format!("{}  Back", ic::ARROW_LEFT)).clicked() {
                        self.view = View::Main;
                    }
                    ui.label(egui::RichText::new("Versions and modpacks").size(22.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let b = theme::accent_btn(&p, &format!("{}  Import modpack", ic::PACKAGE));
                        if ui.add_enabled(idle, b).clicked() {
                            act = Act::Import;
                        }
                    });
                });
                if self.importing {
                    let (d, t) = self.progress;
                    let frac = if t > 0 { d as f32 / t as f32 } else { 0.0 };
                    let text = if t > 0 { format!("{d} / {t} files") } else { "Working…".to_string() };
                    theme::progress(ui, frac, text, t == 0);
                }
                if !self.status.is_empty() {
                    let bad = ["failed", "Could not"].iter().any(|s| self.status.contains(s));
                    ui.label(egui::RichText::new(&self.status).size(12.5).color(if bad { p.danger } else { p.muted }));
                }
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(p.bg).inner_margin(egui::Margin {
                left: 18.0,
                right: 18.0,
                top: 4.0,
                bottom: 14.0,
            }))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing = egui::vec2(12.0, 10.0);
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    theme::section(ui, ic::CUBE, "Installed versions");
                    if rows.is_empty() {
                        theme::muted(ui, "Nothing installed yet. Go back, pick a version and press Install.");
                    }
                    ui.columns(2, |cols| {
                        for (i, row) in rows.iter().enumerate() {
                            let ui = &mut cols[i % 2];
                            theme::card(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if let Some(l) = &self.logos {
                                        theme::logo_image(ui, &l.block, 44.0);
                                    }
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 3.0;
                                        ui.label(egui::RichText::new(&row.id).size(16.0).strong());
                                        ui.horizontal_wrapped(|ui| {
                                            theme::chip(ui, Kind::from_api(&row.kind).label(), p.accent);
                                            match row.loader {
                                                Some(l) => theme::chip(ui, l.name(), p.info),
                                                None => theme::chip(ui, "Vanilla", p.muted),
                                            }
                                            if self.pack.is_none() && current.as_deref() == Some(row.id.as_str()) {
                                                theme::chip(ui, "Selected", p.ok);
                                            }
                                        });
                                        match self.manage.sizes.get(&row.id) {
                                            Some((v, g)) => theme::muted(
                                                ui,
                                                format!("Game files {}  ·  Worlds and mods {}", fmt_size(*v), fmt_size(*g)),
                                            ),
                                            None => theme::muted(ui, "Counting…"),
                                        }
                                    });
                                });
                                if self.manage.confirm.as_deref() == Some(row.id.as_str()) {
                                    let deps = if row.loader.is_none() {
                                        installed::dependents(&self.inst, &row.id)
                                    } else {
                                        vec![]
                                    };
                                    ui.label(egui::RichText::new("Remove this version?").color(p.danger).strong());
                                    if !deps.is_empty() {
                                        theme::muted(ui, format!("This also removes: {}", deps.join(", ")));
                                    }
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.add(theme::danger_btn(&p, "Remove game files")).clicked() {
                                            act = Act::Delete(row.id.clone(), false);
                                        }
                                        if ui.add(theme::danger_btn(&p, "Remove everything")).on_hover_text("Also deletes worlds, mods and settings").clicked() {
                                            act = Act::Delete(row.id.clone(), true);
                                        }
                                        if ui.button("Cancel").clicked() {
                                            act = Act::Cancel;
                                        }
                                    });
                                    theme::muted(ui, "\"Game files\" keeps your worlds and mods.");
                                } else {
                                    ui.horizontal_wrapped(|ui| {
                                        let use_btn = theme::accent_btn(&p, &format!("{}  Use", ic::PLAY));
                                        if ui.add_enabled(idle, use_btn).clicked() {
                                            act = Act::Use { base: row.base.clone(), kind: row.kind.clone(), loader: row.loader };
                                        }
                                        if ui
                                            .add_enabled(idle, egui::Button::new(format!("{}  Repair", ic::ARROW_CLOCKWISE)))
                                            .on_hover_text("Check the files and download anything missing")
                                            .clicked()
                                        {
                                            act = Act::Repair { base: row.base.clone(), kind: row.kind.clone(), loader: row.loader };
                                        }
                                        if ui.button(ic::FOLDER_OPEN).on_hover_text("Open game folder").clicked() {
                                            act = Act::Folder(self.paths.instance(&row.id));
                                        }
                                        if ui.add_enabled(idle, theme::danger_btn(&p, ic::TRASH)).on_hover_text("Remove").clicked() {
                                            act = Act::Ask(row.id.clone());
                                        }
                                    });
                                }
                            });
                        }
                    });

                    ui.add_space(8.0);
                    theme::section(ui, ic::PACKAGE, "Modpacks");
                    if self.cfg.modpacks.is_empty() {
                        theme::muted(ui, "No modpacks yet. Use Import modpack for a Modrinth (.mrpack) or CurseForge (.zip) pack.");
                    }
                    ui.columns(2, |cols| {
                        for (i, m) in self.cfg.modpacks.iter().enumerate() {
                            let ui = &mut cols[i % 2];
                            theme::card(ui, |ui| {
                                ui.horizontal(|ui| {
                                    if let Some(l) = &self.logos {
                                        theme::logo_image(ui, &l.block, 44.0);
                                    }
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 3.0;
                                        ui.label(egui::RichText::new(&m.name).size(16.0).strong());
                                        ui.horizontal_wrapped(|ui| {
                                            theme::chip(ui, &m.mc, p.accent);
                                            let ln = Loader::ALL.iter().find(|l| l.slug() == m.loader).map_or("Vanilla", |l| l.name());
                                            theme::chip(ui, ln, p.info);
                                            if self.pack.as_ref() == Some(&m.folder) {
                                                theme::chip(ui, "Selected", p.ok);
                                            }
                                        });
                                        match self.manage.sizes.get(&format!("pack:{}", m.folder)) {
                                            Some((_, g)) => theme::muted(ui, format!("Size {}", fmt_size(*g))),
                                            None => theme::muted(ui, "Counting…"),
                                        }
                                    });
                                });
                                if self.manage.confirm_pack == Some(i) {
                                    ui.label(egui::RichText::new("Remove this modpack and its worlds, mods and settings?").color(p.danger));
                                    ui.horizontal(|ui| {
                                        if ui.add(theme::danger_btn(&p, "Remove")).clicked() {
                                            act = Act::DeletePack(i);
                                        }
                                        if ui.button("Cancel").clicked() {
                                            act = Act::CancelPack;
                                        }
                                    });
                                } else {
                                    ui.horizontal_wrapped(|ui| {
                                        if ui.add_enabled(idle, theme::accent_btn(&p, &format!("{}  Use", ic::PLAY))).clicked() {
                                            act = Act::UsePack(i);
                                        }
                                        if ui.button(ic::FOLDER_OPEN).on_hover_text("Open game folder").clicked() {
                                            act = Act::Folder(self.paths.instances_dir.join(&m.folder));
                                        }
                                        if ui.add_enabled(idle, theme::danger_btn(&p, ic::TRASH)).on_hover_text("Remove").clicked() {
                                            act = Act::AskPack(i);
                                        }
                                    });
                                }
                            });
                        }
                    });
                });
            });

        match act {
            Act::None => {}
            Act::Use { base, kind, loader } => {
                self.select_profile(base, &kind, loader, None);
                self.view = View::Main;
            }
            Act::Repair { base, kind, loader } => {
                self.select_profile(base, &kind, loader, None);
                self.view = View::Main;
                self.start_install(ctx);
            }
            Act::Folder(path) => open_folder(&path),
            Act::Ask(id) => self.manage.confirm = Some(id),
            Act::Delete(id, with_data) => self.delete_profile(&id, with_data),
            Act::Cancel => self.manage.confirm = None,
            Act::UsePack(i) => {
                if let Some(m) = self.cfg.modpacks.get(i).cloned() {
                    let kind = self
                        .inst
                        .versions
                        .iter()
                        .find(|v| v.id == m.mc)
                        .map(|v| v.kind.clone())
                        .unwrap_or_else(|| "release".to_string());
                    let loader = Loader::ALL.iter().copied().find(|l| l.slug() == m.loader);
                    self.select_profile(m.mc, &kind, loader, Some(m.folder));
                    self.view = View::Main;
                }
            }
            Act::AskPack(i) => self.manage.confirm_pack = Some(i),
            Act::DeletePack(i) => self.delete_pack(i),
            Act::CancelPack => self.manage.confirm_pack = None,
            Act::Import => {
                if let Some(file) = rfd::FileDialog::new().add_filter("Modpack", &["mrpack", "zip"]).pick_file() {
                    self.start_import(ctx, file);
                }
            }
        }
    }
}
