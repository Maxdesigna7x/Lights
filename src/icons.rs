use gtk4::{
    DrawingArea,
    cairo::{LineCap, LineJoin, LinearGradient},
    prelude::*,
};
use std::f64::consts::{PI, TAU};

pub fn effect(name: &'static str) -> DrawingArea {
    let area = DrawingArea::builder()
        .content_width(22)
        .content_height(22)
        .build();
    area.set_draw_func(move |_, c, w, h| {
        c.translate(w as f64 / 2., h as f64 / 2.);
        c.set_line_cap(LineCap::Round);
        c.set_line_join(LineJoin::Round);
        c.set_line_width(1.8);
        let gradient = LinearGradient::new(-8., 0., 8., 0.);
        let colors = match name {
            "Rainbow Wave" | "Rainbow" => vec![
                (1., 0.46, 0.51),
                (1., 0.76, 0.37),
                (0.65, 0.9, 0.46),
                (0.33, 0.85, 0.94),
                (0.79, 0.56, 1.),
            ],
            "Custom" | "Color Shift" | "Color Wave" => vec![(0.55, 0.83, 1.), (0.93, 0.52, 0.94)],
            "Color Pulse" => vec![(1., 0.52, 0.61)],
            "Rain" => vec![(0.47, 0.8, 1.)],
            _ => vec![(0.88, 0.9, 0.92)],
        };
        for (i, (r, g, b)) in colors.iter().enumerate() {
            gradient.add_color_stop_rgb(i as f64 / (colors.len() - 1).max(1) as f64, *r, *g, *b);
        }
        c.set_source(&gradient).unwrap();
        match name {
            "Direct" => {
                c.arc(0., 0., 6., 0., TAU);
                c.fill().unwrap();
            }
            "Custom" => {
                c.arc(0., 0., 7., 0., TAU);
                c.fill().unwrap();
            }
            "Color Shift" => {
                for sign in [-1., 1.] {
                    c.move_to(-7. * sign, -3. * sign);
                    c.line_to(7. * sign, -3. * sign);
                    c.line_to(4. * sign, -6. * sign);
                    c.move_to(7. * sign, -3. * sign);
                    c.line_to(4. * sign, 0.);
                }
            }
            "Color Pulse" => {
                c.move_to(-9., 0.);
                for (x, y) in [(-5., 0.), (-2., -7.), (2., 7.), (5., 0.), (9., 0.)] {
                    c.line_to(x, y)
                }
            }
            "Rainbow Wave" | "Color Wave" => {
                let lines: &[f64] = if name == "Rainbow Wave" {
                    &[-3., 3.]
                } else {
                    &[0.]
                };
                for &y in lines {
                    c.move_to(-8., y);
                    c.curve_to(-2., y - 10., 2., y + 10., 8., y);
                }
            }
            "Visor" => {
                c.move_to(-9., 0.);
                c.curve_to(-4., -8., 4., -8., 9., 0.);
                c.curve_to(4., 8., -4., 8., -9., 0.);
                c.new_sub_path();
                c.arc(0., 0., 2., 0., TAU);
            }
            "Rain" => {
                for (x, y) in [(-5., -4.), (1., -7.), (7., -4.), (-1., 1.), (5., 3.)] {
                    c.move_to(x, y);
                    c.rel_line_to(-2., 4.);
                }
            }
            "Marquee" => {
                for x in [-6., 0., 6.] {
                    c.move_to(x - 2., -4.);
                    c.line_to(x + 1., 0.);
                    c.line_to(x - 2., 4.);
                }
            }
            "Rainbow" => {
                for r in [8., 5., 2.] {
                    c.new_sub_path();
                    c.arc(0., 4., r, PI, TAU);
                }
            }
            "Sequential" => {
                c.set_line_width(3.);
                for (x, h) in [(-6., 3.), (-2., 6.), (2., 9.), (6., 12.)] {
                    c.move_to(x, 6.);
                    c.rel_line_to(0., -h);
                }
            }
            _ => {}
        }
        c.stroke().unwrap();
    });
    area
}
