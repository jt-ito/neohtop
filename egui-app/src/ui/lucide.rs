//! The lucide icons NeoHtop uses on its stat cards, drawn as strokes on lucide's 24x24 grid.

use super::widgets::cr;
use eframe::egui::{Color32, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

#[derive(Clone, Copy)]
pub enum Lu {
    Cpu,
    MemoryStick,
    Gpu,
    HardDrive,
    Server,
    Network,
    Pin,
    Info,
    X,
    Copy,
    Check,
}

pub fn draw(p: &Painter, icon: Lu, r: Rect, c: Color32) {
    let s = r.width().min(r.height()) / 24.0;
    let o = r.center() - Vec2::splat(12.0 * s);
    let pt = |x: f32, y: f32| Pos2::new(o.x + x * s, o.y + y * s);
    let st = Stroke::new((2.0 * s).max(1.3), c);
    let line = |a: (f32, f32), b: (f32, f32)| {
        p.line_segment([pt(a.0, a.1), pt(b.0, b.1)], st);
    };
    let poly = |v: &[(f32, f32)]| {
        p.line(v.iter().map(|(x, y)| pt(*x, *y)).collect(), st);
    };
    let rr = |x: f32, y: f32, w: f32, h: f32, rad: f32| {
        p.rect_stroke(Rect::from_min_size(pt(x, y), Vec2::new(w * s, h * s)), cr(rad * s), st, StrokeKind::Middle);
    };
    let dot = |x: f32, y: f32| {
        p.circle_filled(pt(x, y), (1.2 * s).max(1.0), c);
    };
    match icon {
        Lu::Cpu => {
            rr(4.0, 4.0, 16.0, 16.0, 2.0);
            rr(9.0, 9.0, 6.0, 6.0, 1.0);
            for (a, b) in [
                ((15.0, 2.0), (15.0, 4.0)),
                ((15.0, 20.0), (15.0, 22.0)),
                ((2.0, 15.0), (4.0, 15.0)),
                ((2.0, 9.0), (4.0, 9.0)),
                ((20.0, 15.0), (22.0, 15.0)),
                ((20.0, 9.0), (22.0, 9.0)),
                ((9.0, 2.0), (9.0, 4.0)),
                ((9.0, 20.0), (9.0, 22.0)),
            ] {
                line(a, b);
            }
        }
        Lu::MemoryStick => {
            rr(2.0, 5.0, 20.0, 14.0, 2.0);
            line((2.0, 15.0), (22.0, 15.0));
            for x in [6.0, 10.0, 14.0, 18.0] {
                line((x, 19.0), (x, 16.0));
            }
            for x in [8.0, 12.0, 16.0] {
                line((x, 11.0), (x, 9.0));
            }
        }
        Lu::Gpu => {
            line((2.0, 21.0), (2.0, 3.0));
            rr(2.0, 5.0, 20.0, 14.0, 2.0);
            p.circle_stroke(pt(16.0, 11.0), 2.0 * s, st);
            p.circle_stroke(pt(8.0, 11.0), 2.0 * s, st);
            poly(&[(7.0, 19.0), (7.0, 20.0), (8.0, 21.0), (13.0, 21.0), (14.0, 20.0), (14.0, 19.0)]);
        }
        Lu::HardDrive => {
            line((22.0, 12.0), (2.0, 12.0));
            poly(&[(2.0, 18.0), (2.0, 12.0), (5.45, 5.11), (7.24, 4.0), (16.76, 4.0), (18.55, 5.11), (22.0, 12.0), (22.0, 18.0), (20.0, 20.0), (4.0, 20.0), (2.0, 18.0)]);
            dot(6.0, 16.0);
            dot(10.0, 16.0);
        }
        Lu::Server => {
            rr(2.0, 2.0, 20.0, 8.0, 2.0);
            rr(2.0, 14.0, 20.0, 8.0, 2.0);
            dot(6.0, 6.0);
            dot(6.0, 18.0);
        }
        Lu::Pin => {
            line((12.0, 17.0), (12.0, 22.0));
            poly(&[
                (9.0, 10.76), (8.5, 11.7), (7.9, 12.3), (6.1, 13.2), (5.0, 15.24), (5.0, 16.0), (6.0, 17.0), (18.0, 17.0), (19.0, 16.0),
                (19.0, 15.24), (17.9, 13.2), (16.1, 12.3), (15.5, 11.7), (15.0, 10.76), (15.0, 7.0), (16.0, 6.0), (17.5, 5.0), (18.0, 4.0),
                (17.5, 3.0), (16.0, 2.0), (8.0, 2.0), (6.5, 3.0), (6.0, 4.0), (6.5, 5.0), (8.0, 6.0), (9.0, 7.0), (9.0, 10.76),
            ]);
        }
        Lu::Info => {
            // Lucide "info": circle r=10, stem M12 16v-4, dot M12 8h.01, all round-capped at the stroke width.
            let w = (2.0 * s).max(1.3);
            p.circle_stroke(pt(12.0, 12.0), 10.0 * s, st);
            let cx = pt(12.0, 12.0).x;
            let stem = Rect::from_min_max(Pos2::new(cx - w / 2.0, pt(0.0, 12.0).y - w / 2.0), Pos2::new(cx + w / 2.0, pt(0.0, 16.0).y + w / 2.0));
            p.rect_filled(stem, cr(w / 2.0), c);
            p.circle_filled(pt(12.0, 8.0), w / 2.0, c);
        }
        Lu::Copy => {
            rr(8.0, 8.0, 14.0, 14.0, 2.0);
            poly(&[(4.0, 16.0), (2.6, 15.4), (2.0, 14.0), (2.0, 4.0), (2.6, 2.6), (4.0, 2.0), (14.0, 2.0), (15.4, 2.6), (16.0, 4.0)]);
        }
        Lu::Check => poly(&[(20.0, 6.0), (9.0, 17.0), (4.0, 12.0)]),
        Lu::X => {
            line((18.0, 6.0), (6.0, 18.0));
            line((6.0, 6.0), (18.0, 18.0));
        }
        Lu::Network => {
            rr(16.0, 16.0, 6.0, 6.0, 1.0);
            rr(2.0, 16.0, 6.0, 6.0, 1.0);
            rr(9.0, 2.0, 6.0, 6.0, 1.0);
            poly(&[(5.0, 16.0), (5.0, 13.0), (6.0, 12.0), (18.0, 12.0), (19.0, 13.0), (19.0, 16.0)]);
            line((12.0, 12.0), (12.0, 8.0));
        }
    }
}
