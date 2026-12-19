use gtk4::{
    DrawingArea,
    cairo::{Context, LineCap, LineJoin, LinearGradient, RadialGradient},
    prelude::*,
};
use std::f64::consts::TAU;
fn bulb(c: &Context) {
    c.move_to(-14., 27.);
    c.curve_to(-21., 27., -12., 17., -26., 2.);
    c.curve_to(-44., -20., -28., -49., 0., -49.);
    c.curve_to(28., -49., 44., -20., 26., 2.);
    c.curve_to(12., 17., 21., 27., 14., 27.);
    c.close_path();
    c.move_to(-22., -17.);
    c.curve_to(-21., -30., -12., -38., 0., -38.);
    for sign in [-1., 1.] {
        c.move_to(sign * 5., 26.);
        c.curve_to(sign * 5., 8., sign * 7., -2., sign * 13., -9.);
    }
    c.move_to(-14., 35.);
    c.line_to(14., 35.);
    c.move_to(-11., 43.);
    c.line_to(11., 43.);
    c.move_to(-8., 44.);
    c.curve_to(-6., 53., 6., 53., 8., 44.);
}
fn halo(c: &Context, y: f64, r: f64, rgb: [f64; 3], alpha: f64) {
    let g = RadialGradient::new(0., y, 0., 0., y, r);
    for (v, a) in [(0., alpha), (1., 0.)] {
        g.add_color_stop_rgba(v, rgb[0], rgb[1], rgb[2], a);
    }
    c.set_source(&g).unwrap();
    c.paint().unwrap();
}
fn glow(c: &Context, h: f64) {
    for (w, a) in [
        (40., 0.012),
        (29., 0.02),
        (20., 0.031),
        (13., 0.05),
        (8., 0.08),
        (4., 1.),
    ] {
        let g = LinearGradient::new(0., -h, 0., h);
        g.add_color_stop_rgba(0., 1., 0.78, 0.55, a);
        g.add_color_stop_rgba(0.50, 0.79, 0.79, 0.69, a);
        g.add_color_stop_rgba(1., 0.5, 0.88, 0.96, a);
        c.set_source(&g).unwrap();
        c.set_line_width(w);
        c.stroke_preserve().unwrap();
    }
    c.new_path();
}
pub fn art(kind: &'static str) -> DrawingArea {
    let size = if kind == "hero" { 260 } else { 22 };
    let area = DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .build();
    area.set_draw_func(move |_, c, w, h| {
        c.translate(w as f64 / 2., h as f64 / 2.);
        c.set_line_cap(LineCap::Round);
        c.set_line_join(LineJoin::Round);
        c.set_line_width(1.5);
        c.set_source_rgb(0.88, 0.89, 0.91);
        match kind {
            "hero" => {
                halo(c, 0., 125., [0.5, 0.51, 0.54], 0.22);
                halo(c, -55., 78., [1., 0.67, 0.35], 0.10);
                halo(c, 58., 75., [0.32, 0.78, 0.96], 0.09);
                c.arc(0., 0., 107.5, 0., TAU);
                c.set_source_rgba(0.85, 0.87, 0.9, 0.14);
                c.set_line_width(2.5);
                c.stroke().unwrap();
                c.arc(0., 0., 90., 0., TAU);
                glow(c, 90.);
                bulb(c);
                glow(c, 49.);
            }
            "moon" => {
                c.move_to(-2., -9.);
                c.curve_to(-15., -4., -7., 14., 5., 7.);
                c.line_to(8., 4.);
                c.curve_to(0., 7., -6., -2., -2., -9.);
                c.close_path();
            }
            "scan" => {
                for r in [9., 5.5, 2.] {
                    c.new_sub_path();
                    c.arc(0., 0., r, 1.48, 6.45);
                }
                c.move_to(4., 4.);
                c.line_to(9., 9.);
            }
            _ => {
                if kind == "on" {
                    c.set_source_rgb(0.75, 0.87, 0.62)
                } else {
                    c.set_source_rgb(0.72, 0.72, 0.73)
                }
                c.scale(0.195, 0.195);
                c.set_line_width(7.);
                bulb(c);
            }
        }
        c.stroke().unwrap();
    });
    area
}
