use gtk4::{
    DrawingArea,
    cairo::{Context, LineCap, LineJoin},
    prelude::*,
};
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
pub fn art(kind: &'static str) -> DrawingArea {
    let size = 22;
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
