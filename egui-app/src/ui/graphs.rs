//! A stat card's graph, large: the last minutes, up to an hour.

use super::app::App;
use super::lucide::Lu;
use super::theme::{with_alpha, Theme};
use super::widgets::{bold, cr, font};
use crate::tree::fmt_size;
use eframe::egui::{self, Align2, Color32, Id, Mesh, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2};
use std::time::Instant;

const MINUTES: [u64; 4] = [2, 5, 15, 60];

fn ago(secs: f32) -> String {
    let s = secs.round().max(0.0) as u64;
    if s < 60 { format!("{s}s ago") } else { format!("{}m {}s ago", s / 60, s % 60) }
}

impl App {
    pub fn graph_ui(&mut self, ui: &mut Ui, screen: Rect) {
        let Some(k) = self.procs.graph else { return };
        let t: Theme = self.theme.clone();
        let net = k == 3;
        let (title, color) = [("CPU", t.accent), ("Memory", t.danger), ("GPU", t.ok), ("Network", t.accent)][k];
        let show = |v: f32| if net { format!("{}/s", fmt_size(v as u64)) } else { format!("{v:.1}%") };

        let scrim = ui.interact(screen, Id::new("graph-scrim"), Sense::click_and_drag());
        ui.painter().rect_filled(screen, 0.0, with_alpha(Color32::BLACK, 0.55));
        let rect = Rect::from_center_size(screen.center(), Vec2::new((screen.width() - 60.0).min(960.0), (screen.height() - 60.0).min(540.0)));
        ui.painter().rect_filled(rect.translate(Vec2::new(0.0, 6.0)).expand(1.0), cr(14.0), with_alpha(Color32::BLACK, 0.4));
        ui.painter().rect_filled(rect, cr(14.0), t.surface);
        ui.painter().rect_stroke(rect, cr(14.0), Stroke::new(1.0, t.stroke), StrokeKind::Inside);
        let cy = rect.top() + 30.0;
        ui.painter().text(Pos2::new(rect.left() + 20.0, cy), Align2::LEFT_CENTER, title, bold(18.0), t.text);
        let x = Rect::from_center_size(Pos2::new(rect.right() - 30.0, cy), Vec2::splat(28.0));
        let close = ui.interact(x, Id::new("graph-close"), Sense::click());
        if close.hovered() {
            ui.painter().rect_filled(x, cr(7.0), t.surface_hi);
        }
        super::lucide::draw(ui.painter(), Lu::X, x.shrink(8.0), t.text_dim);
        for (i, m) in MINUTES.iter().rev().enumerate() {
            let r = Rect::from_min_size(Pos2::new(x.left() - 72.0 - i as f32 * 66.0, cy - 14.0), Vec2::new(60.0, 28.0));
            let label = if *m == 60 { "1 hour".to_string() } else { format!("{m} min") };
            if super::procs::pill(ui, r, Id::new("graph-min").with(i), &label, &t, self.procs.graph_min == *m).clicked() {
                self.procs.graph_min = *m;
            }
        }

        let span = self.procs.graph_min as f32 * 60.0;
        let now = Instant::now();
        // seconds ago, first line, second line (sent)
        let data: Vec<(f32, f32, f32)> = self.procs.hist.iter().map(|s| (now.duration_since(s.at).as_secs_f32(), s.v[k], if net { s.v[4] } else { 0.0 })).filter(|d| d.0 <= span).collect();
        let peak = data.iter().map(|d| d.1.max(d.2)).fold(0.0, f32::max);
        let top = if net { (peak * 1.15).max(1024.0) } else { 100.0 };

        // figures
        let n = data.len().max(1) as f32;
        let avg = data.iter().map(|d| d.1).sum::<f32>() / n;
        let last = data.last().copied().unwrap_or_default();
        let figures: Vec<(&str, String, Color32)> = if net {
            vec![("Received", show(last.1), color), ("Sent", show(last.2), t.warn), ("Average received", show(avg), t.text), ("Average sent", show(data.iter().map(|d| d.2).sum::<f32>() / n), t.text), ("Highest", show(peak), t.text)]
        } else {
            vec![("Now", show(last.1), color), ("Average", show(avg), t.text), ("Highest", show(peak), t.text)]
        };
        let step = (rect.width() - 40.0) / figures.len().max(5) as f32;
        for (i, (label, value, ink)) in figures.iter().enumerate() {
            let x = rect.left() + 20.0 + i as f32 * step;
            ui.painter().text(Pos2::new(x, rect.top() + 72.0), Align2::LEFT_CENTER, *label, font(12.0), t.text_dim);
            ui.painter().text(Pos2::new(x, rect.top() + 93.0), Align2::LEFT_CENTER, value, bold(17.0), *ink);
        }

        // the graph: newest at the right edge
        let chart = Rect::from_min_max(Pos2::new(rect.left() + 20.0, rect.top() + 122.0), Pos2::new(rect.right() - 92.0, rect.bottom() - 40.0));
        let at = |secs: f32, v: f32| Pos2::new(chart.right() - secs / span * chart.width(), chart.bottom() - (v / top).clamp(0.0, 1.0) * chart.height());
        for i in 0..=4 {
            let v = top * i as f32 / 4.0;
            let y = at(0.0, v).y;
            ui.painter().line_segment([Pos2::new(chart.left(), y), Pos2::new(chart.right(), y)], Stroke::new(1.0, with_alpha(t.stroke, 0.7)));
            ui.painter().text(Pos2::new(chart.right() + 10.0, y), Align2::LEFT_CENTER, if net { show(v) } else { format!("{v:.0}%") }, font(11.5), t.text_faint);
        }
        ui.painter().text(Pos2::new(chart.left(), chart.bottom() + 18.0), Align2::LEFT_CENTER, if span >= 3600.0 { "1 hour ago".into() } else { format!("{} minutes ago", self.procs.graph_min) }, font(11.5), t.text_faint);
        ui.painter().text(Pos2::new(chart.right(), chart.bottom() + 18.0), Align2::RIGHT_CENTER, "Now", font(11.5), t.text_faint);
        // a pause, or time on another tab, leaves a gap instead of a made-up line
        let runs = data.chunk_by(|a, b| a.0 - b.0 < 10.0);
        for run in runs {
            let line = |pick: fn(&(f32, f32, f32)) -> f32, color: Color32| {
                let pts: Vec<Pos2> = run.iter().map(|d| at(d.0, pick(d))).collect();
                let mut area = Mesh::default();
                for (i, p) in pts.iter().enumerate() {
                    area.colored_vertex(*p, with_alpha(color, 0.16));
                    area.colored_vertex(Pos2::new(p.x, chart.bottom()), with_alpha(color, 0.16));
                    if i > 0 {
                        let v = i as u32 * 2;
                        area.add_triangle(v - 2, v - 1, v);
                        area.add_triangle(v - 1, v, v + 1);
                    }
                }
                ui.painter().add(Shape::mesh(area));
                ui.painter().add(Shape::line(pts, Stroke::new(1.8, color)));
            };
            line(|d| d.1, color);
            if net {
                line(|d| d.2, t.warn);
            }
        }
        if data.len() < 2 {
            ui.painter().text(chart.center(), Align2::CENTER_CENTER, "Collecting history…", font(13.0), t.text_faint);
        }

        // the reading under the mouse
        let hover = ui.input(|i| i.pointer.hover_pos()).filter(|p| chart.contains(*p));
        if let Some(p) = hover {
            let secs = (chart.right() - p.x) / chart.width() * span;
            let near = data.iter().min_by(|a, b| (a.0 - secs).abs().total_cmp(&(b.0 - secs).abs())).filter(|d| (d.0 - secs).abs() < (span / 60.0).max(3.0));
            if let Some(d) = near {
                let c = at(d.0, d.1);
                ui.painter().line_segment([Pos2::new(c.x, chart.top()), Pos2::new(c.x, chart.bottom())], Stroke::new(1.0, t.text_faint));
                ui.painter().circle_filled(c, 3.5, color);
                let text = if net { format!("↓ {}   ↑ {}   ·   {}", show(d.1), show(d.2), ago(d.0)) } else { format!("{}   ·   {}", show(d.1), ago(d.0)) };
                let g = ui.painter().layout_no_wrap(text, font(12.5), t.text);
                let w = g.size().x + 20.0;
                let tip = Rect::from_min_size(Pos2::new((c.x - w / 2.0).clamp(chart.left(), chart.right() - w), chart.top() + 6.0), Vec2::new(w, 28.0));
                ui.painter().rect_filled(tip, cr(7.0), t.surface_hi);
                ui.painter().rect_stroke(tip, cr(7.0), Stroke::new(1.0, t.stroke), StrokeKind::Inside);
                ui.painter().galley(tip.min + Vec2::new(10.0, 14.0 - g.size().y / 2.0), g, t.text);
            }
        }

        let outside = scrim.clicked() && ui.input(|i| i.pointer.interact_pos().is_some_and(|p| !rect.contains(p)));
        if close.clicked() || outside || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.procs.graph = None;
        }
    }
}
