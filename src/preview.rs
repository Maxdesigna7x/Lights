use crate::rgb::{State, gradient};
use gtk4::{
    DrawingArea,
    cairo::{Context, LineCap, LinearGradient},
    prelude::*,
};
use std::{
    cell::RefCell,
    f64::consts::{FRAC_PI_2, TAU},
    rc::Rc,
    time::Instant,
};
type Rgb = [f64; 3];
fn rgb(s: &str) -> Rgb {
    [0, 2, 4].map(|k| u8::from_str_radix(&s[k..k + 2], 16).unwrap() as f64 / 255.)
}
fn mix(a: Rgb, b: Rgb, v: f64) -> Rgb {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * v.clamp(0., 1.))
}
fn light(s: &State, i: usize, t: f64) -> Rgb {
    let dark = [0.28, 0.30, 0.32];
    if s.off {
        return dark;
    }
    let x = i as f64 / 9.;
    let a = rgb(&s.color);
    let b = rgb(&s.second);
    let pulse = (t * TAU).cos() * 0.5 + 0.5;
    let phase = |v: f64| v.rem_euclid(1.);
    let hue = |v: f64| [0., -0.333, 0.333].map(|offset| ((v + offset) * TAU).cos() * 0.44 + 0.56);
    let dim = [0.12, 0.13, 0.15];
    match s.mode {
        1 => rgb(&gradient(&s.color, &s.second, i)),
        2 => mix(a, b, pulse),
        3 => mix(
            dim,
            if t.fract() < 0.5 { a } else { b },
            (2. * TAU * t).sin().abs(),
        ),
        4 => hue(t - x * 0.73),
        5 => mix(a, b, ((x - t) * TAU).cos() * 0.5 + 0.5),
        6 => mix(dim, mix(a, b, x), 1. - (pulse - x).abs() * 3.),
        7 => mix(
            dim,
            if i % 3 == 0 { b } else { a },
            phase(x * 1.8 - t * 2.).powi(4),
        ),
        8 => mix(
            dim,
            a,
            if (i + (t * 10.) as usize) % 3 == 0 {
                1.
            } else {
                0.18
            },
        ),
        9 => hue(t),
        10 => mix(dim, a, if phase(t) * 1.2 > x { 1. } else { 0. }),
        _ => a,
    }
}
fn rect(c: &Context, x: f64, y: f64, w: f64, h: f64, r: f64) {
    c.new_sub_path();
    for (k, (u, v)) in [
        (x + w - r, y + r),
        (x + w - r, y + h - r),
        (x + r, y + h - r),
        (x + r, y + r),
    ]
    .into_iter()
    .enumerate()
    {
        let angle = k as f64 * FRAC_PI_2;
        c.arc(u, v, r, angle - FRAC_PI_2, angle);
    }
    c.close_path();
}
fn module(c: &Context, s: &State, t: f64) {
    let slab = LinearGradient::new(-26., 0., 26., 0.);
    for (v, b) in [(0., 0.16), (0.35, 0.22), (0.88, 0.10), (1., 0.14)] {
        slab.add_color_stop_rgb(v, b, b + 0.01, b + 0.025);
    }
    rect(c, -24., -87., 46., 174., 5.);
    c.set_source(&slab).unwrap();
    c.fill_preserve().unwrap();
    c.set_source_rgb(0.32, 0.33, 0.34);
    c.set_line_width(1.);
    c.stroke().unwrap();
    for i in 0..32 {
        if i == 17 {
            continue;
        }
        let y = -78. + i as f64 * 4.95;
        c.set_source_rgb(0.81, 0.65, 0.4);
        c.rectangle(17., y, 5., 3.45);
        c.fill().unwrap();
    }
    for i in 0..6 {
        let y = -72. + i as f64 * 25.;
        rect(c, -12., y, 22., 18., 2.);
        c.set_source_rgb(0.045, 0.05, 0.055);
        c.fill_preserve().unwrap();
        c.set_source_rgb(0.29, 0.30, 0.32);
        c.stroke().unwrap();
        c.set_source_rgb(0.20, 0.21, 0.23);
        c.rectangle(-11., y + 1., 20., 1.);
        c.fill().unwrap();
        for j in 0..3 {
            c.set_source_rgb(0.69, 0.61, 0.47);
            c.rectangle(11.5, y + 3. + j as f64 * 5., 2., 2.);
            c.fill().unwrap();
        }
    }
    for y in [-81., 81.] {
        c.set_source_rgb(0.07, 0.07, 0.07);
        c.arc(12., y, 2.6, 0., TAU);
        c.fill_preserve().unwrap();
        c.set_source_rgb(0.5, 0.45, 0.31);
        c.stroke().unwrap();
    }
    c.set_line_cap(LineCap::Round);
    c.move_to(-12., -83.);
    c.line_to(-18., -83.);
    c.curve_to(-23., -83., -24., -80., -24., -75.);
    c.line_to(-24., 75.);
    c.curve_to(-24., 80., -23., 83., -18., 83.);
    c.line_to(-12., 83.);
    let colors: [Rgb; 10] = std::array::from_fn(|i| light(s, i, t));
    let haze = (1..=18).rev().map(|i| {
        let radius = i as f64;
        (6. + 2. * radius, 0.090 * (-radius / 5.5).exp())
    });
    for (width, opacity) in haze.chain([(6., 1.), (2., 0.38)]) {
        if s.off && width > 6. {
            continue;
        }
        let g = LinearGradient::new(0., -83., 0., 83.);
        for (i, color) in colors.iter().copied().enumerate() {
            let [r, b, d] = if width == 2. {
                mix(color, [1.; 3], 0.6)
            } else {
                color
            };
            g.add_color_stop_rgba(i as f64 / 9., r, b, d, opacity);
        }
        c.set_source(&g).unwrap();
        c.set_line_width(width);
        c.stroke_preserve().unwrap();
    }
    c.new_path();
}
pub struct Preview {
    pub area: DrawingArea,
    state: Rc<RefCell<(State, usize, Instant)>>,
}
impl Preview {
    pub fn new() -> Self {
        let area = DrawingArea::builder()
            .content_width(340)
            .content_height(219)
            .build();
        let state = Rc::new(RefCell::new((State::read(), 3usize, Instant::now())));
        let data = state.clone();
        area.set_draw_func(move |_, c, w, h| {
            let (s, n, start) = &*data.borrow();
            for i in 0..*n {
                c.save().unwrap();
                c.translate(
                    w as f64 / 2. + (i as f64 - (*n as f64 - 1.) / 2.) * 78.,
                    h as f64 / 2.,
                );
                module(c, s, start.elapsed().as_secs_f64() / 3.);
                c.restore().unwrap();
            }
        });
        let data = state.clone();
        let weak = area.downgrade();
        gtk4::glib::timeout_add_local(std::time::Duration::from_millis(50), move || {
            let Some(area) = weak.upgrade() else {
                return gtk4::glib::ControlFlow::Break;
            };
            let s = &data.borrow().0;
            if area.is_mapped() && !s.off && s.mode >= 2 {
                area.queue_draw()
            }
            gtk4::glib::ControlFlow::Continue
        });
        Self { area, state }
    }
    pub fn update(&self, s: &State) {
        let mut st = self.state.borrow_mut();
        st.0 = s.clone();
        st.2 = Instant::now();
        self.area.queue_draw();
    }
    pub fn count(&self, n: usize) {
        self.state.borrow_mut().1 = n.min(4);
        self.area.queue_draw();
    }
}
