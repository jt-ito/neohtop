//! Startup tab: what starts with Windows, each with a switch.

use super::app::App;
use super::lucide::Lu;
use super::procs::HEADER_H;
use super::theme::with_alpha;
use super::widgets::{self, bold, cr, font};
use crate::startup::{Entry, Source};
use eframe::egui::{self, Align2, Color32, Id, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};
use std::sync::mpsc;
use std::time::{Duration, Instant};

type Answer = (String, Result<(), String>);

#[derive(Default)]
pub struct Startup {
    entries: Vec<Entry>,
    /// When the list was last read.
    at: Option<Instant>,
    /// The change being made (its source and id), and where the answer arrives.
    job: Option<((Source, String), mpsc::Receiver<Answer>)>,
}

impl App {
    pub fn startup_ui(&mut self, ui: &mut Ui, screen: Rect) {
        let t = self.theme.clone();
        let demo = crate::scan::demo::enabled();
        if let Some((_, rx)) = &self.startup.job {
            if let Ok((name, result)) = rx.try_recv() {
                if let Err(e) = result {
                    self.toasts.push(format!("{name}: {e}"), t.danger);
                }
                self.startup.job = None;
                self.startup.at = None;
            }
        }
        // other programs change the list too
        if self.startup.job.is_none() && self.startup.at.is_none_or(|a| !demo && a.elapsed() > Duration::from_secs(5)) {
            self.startup.entries = crate::startup::list();
            self.startup.at = Some(Instant::now());
            let bits = self.startup.entries.iter().fold(0, |b, e| b | crate::i18n::scripts_of(&e.name) | crate::i18n::scripts_of(&e.command));
            self.procs.name_scripts |= bits;
        }

        let w = (screen.width() - 48.0).min(820.0);
        let left = screen.center().x - w / 2.0;
        let top = screen.top() + HEADER_H + 34.0;
        ui.painter().text(Pos2::new(left, top), Align2::LEFT_CENTER, "Startup apps", bold(20.0), t.text);
        ui.painter().text(Pos2::new(left, top + 25.0), Align2::LEFT_CENTER, "These start when you sign in to Windows. Turning one off doesn't remove it.", font(13.0), t.text_dim);
        let on = self.startup.entries.iter().filter(|e| e.enabled).count();
        ui.painter().text(Pos2::new(left + w, top), Align2::RIGHT_CENTER, format!("{on} of {} on", self.startup.entries.len()), font(13.0), t.text_dim);

        let list = Rect::from_min_max(Pos2::new(left, top + 50.0), Pos2::new(left + w + 14.0, screen.bottom() - 12.0));
        if self.startup.entries.is_empty() {
            ui.painter().text(Pos2::new(screen.center().x, list.top() + 60.0), Align2::CENTER_CENTER, "Nothing starts with Windows.", font(14.0), t.text_dim);
        }
        let ctx = ui.ctx().clone();
        let mut icons = 2u32;
        let mut change = None;
        let entries = self.startup.entries.clone();
        let blocked = self.modal.is_some();
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(list));
        egui::ScrollArea::vertical().id_salt("startup-rows").auto_shrink([false, false]).show(&mut inner, |ui| {
            for (i, e) in entries.iter().enumerate() {
                let (slot, _) = ui.allocate_exact_size(Vec2::new(w, 64.0), Sense::hover());
                if !ui.is_rect_visible(slot) {
                    continue;
                }
                let r = Rect::from_min_size(slot.min, Vec2::new(w, 56.0));
                ui.painter().rect_filled(r, cr(10.0), t.surface);
                ui.painter().rect_stroke(r, cr(10.0), Stroke::new(1.0, t.stroke), StrokeKind::Inside);
                let cy = r.center().y;
                let icon = Rect::from_center_size(Pos2::new(r.left() + 30.0, cy), Vec2::splat(28.0));
                let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                match e.file.as_ref().and_then(|f| self.procs.icon_for(&ctx, f, &mut icons)) {
                    Some(tex) => {
                        ui.painter().image(tex.id(), icon, uv, Color32::WHITE);
                    }
                    None => super::lucide::draw(ui.painter(), Lu::AppWindow, icon.shrink(3.0), t.text_faint),
                }

                let tgl = Rect::from_center_size(Pos2::new(r.right() - 36.0, cy), Vec2::new(44.0, 26.0));
                let who = match e.source {
                    _ if e.locked => "Set by your organisation",
                    Source::Store => "Store app",
                    s if s.everyone() => "All users",
                    _ => "Only you",
                };
                let who_r = ui.painter().text(Pos2::new(tgl.left() - 58.0, cy), Align2::RIGHT_CENTER, who, font(12.0), t.text_dim);
                if let Some(f) = &e.file {
                    let b = Rect::from_center_size(Pos2::new(tgl.left() - 26.0, cy), Vec2::splat(28.0));
                    let resp = ui.interact(b, Id::new("startup-file").with(i), Sense::click()).on_hover_text("Open file location");
                    if resp.hovered() {
                        ui.painter().rect_filled(b, cr(7.0), t.surface_hi);
                    }
                    super::lucide::draw(ui.painter(), Lu::Folder, b.shrink(6.5), t.text_dim);
                    if resp.clicked() && !demo {
                        super::app::os_open(&f.to_string_lossy(), true);
                    }
                }
                let (x, room) = (r.left() + 56.0, who_r.left() - r.left() - 70.0);
                ui.painter().text(Pos2::new(x, cy - 9.0), Align2::LEFT_CENTER, widgets::truncate(ui.painter(), &e.name, &bold(14.0), room), bold(14.0), if e.enabled { t.text } else { t.text_dim });
                ui.painter().text(Pos2::new(x, cy + 11.0), Align2::LEFT_CENTER, widgets::truncate(ui.painter(), &e.command, &font(12.0), room), font(12.0), t.text_faint);

                let busy = self.startup.job.as_ref().is_some_and(|j| j.0 .0 == e.source && j.0 .1 == e.id);
                let mut v = e.enabled != busy;
                let locked = e.locked || blocked || self.startup.job.is_some();
                ui.add_enabled_ui(!locked, |ui| {
                    let resp = widgets::toggle(ui, tgl, Id::new("startup-on").with((e.source as u8, &e.id)), &mut v, &t);
                    if resp.changed() && !locked {
                        change = Some((e.clone(), v));
                    } else if e.source.everyone() {
                        resp.on_hover_text("Needs administrator permission");
                    }
                });
                if e.locked {
                    ui.painter().rect_filled(tgl, cr(13.0), with_alpha(t.surface, 0.6));
                }
            }
        });
        if let Some((e, on)) = change {
            if demo {
                if let Some(x) = self.startup.entries.iter_mut().find(|x| x.id == e.id) {
                    x.enabled = on;
                }
                return;
            }
            let (tx, rx) = mpsc::channel();
            self.startup.job = Some(((e.source, e.id.clone()), rx));
            std::thread::spawn(move || {
                let result = crate::startup::set(e.source, &e.id, on);
                let _ = tx.send((e.name, result));
                ctx.request_repaint();
            });
        }
    }
}
