mod art;
mod icons;
mod preview;
mod rgb;
mod tray;
use async_channel::Sender;
use gtk4::{self as gtk, Button, Label, Orientation::*, gdk, gio, glib, prelude::*};
use ksni::blocking::TrayMethods;
use rgb::State;
use std::time::Instant;

const PALETTE: [(&str, &str, &str); 7] = [
    ("Rojo", "FF526E", "e85e76"),
    ("Naranja", "FFAC52", "eda35e"),
    ("Verde", "BDFA78", "addb79"),
    ("Turquesa", "42E5ED", "56c9d4"),
    ("Azul", "4268FF", "436bdd"),
    ("Violeta", "AB65FF", "aa59cf"),
    ("Blanco", "FFFFFF", "e7e3e8"),
];

fn action(tx: &Sender<String>, cmd: &'static str, name: &str) -> Button {
    let b = Button::new();
    b.set_tooltip_text(Some(name));
    b.update_property(&[gtk::accessible::Property::Label(name)]);
    let send = tx.clone();
    b.connect_clicked(move |_| {
        let _ = send.try_send(cmd.into());
    });
    b
}
fn pill(tx: &Sender<String>, cmd: &'static str, title: &str, icon: &'static str) -> Button {
    let b = action(tx, cmd, title);
    b.set_size_request(164, 56);
    let row = gtk::Box::new(Horizontal, 8);
    row.set_halign(gtk::Align::Center);
    if !icon.is_empty() {
        row.append(&art::art(icon));
    }
    row.append(&Label::new(Some(title)));
    b.set_child(Some(&row));
    b
}
struct Ui {
    win: gtk::ApplicationWindow,
    hero: preview::Preview,
    mode: Vec<Button>,
    pair: gtk::Box,
    first: Button,
    second: Button,
    slot: std::rc::Rc<std::cell::Cell<bool>>,
    dots: Vec<Button>,
    night: Button,
    pop: gtk::Popover,
    detail: Label,
    spinner: gtk::Spinner,
    info: Button,
}
impl Ui {
    fn new(app: &gtk::Application, tx: &Sender<String>) -> Self {
        let css = gtk::CssProvider::new();
        let mut rules = include_str!("style.css").to_owned();
        for (_, cmd, col) in PALETTE {
            rules += &format!("button.c{cmd} {{background:#{col};}}\n");
        }
        css.load_from_data(&rules);
        gtk::style_context_add_provider_for_display(
            &gdk::Display::default().unwrap(),
            &css,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
        let win = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Lights")
            .icon_name("focotron")
            .resizable(false)
            .hide_on_close(true)
            .build();
        let bar = gtk::Box::new(Horizontal, 10);
        bar.add_css_class("bar");
        let info = Button::new();
        info.set_child(Some(&art::art("info")));
        info.add_css_class("small");
        info.set_size_request(34, 36);
        info.set_tooltip_text(Some("Dispositivos y estado"));
        let pop = gtk::Popover::new();
        pop.set_parent(&info);
        let detail = Label::new(Some("Pulsa Detectar para ver las luces disponibles."));
        detail.set_wrap(true);
        detail.set_max_width_chars(32);
        pop.set_child(Some(&detail));
        let p = pop.clone();
        info.connect_clicked(move |_| p.popup());
        let p = pop.clone();
        info.connect_destroy(move |_| p.unparent());
        bar.append(&info);
        let spinner = gtk::Spinner::new();
        bar.append(&spinner);
        let space = gtk::Box::new(Horizontal, 0);
        space.set_hexpand(true);
        bar.append(&space);
        for (name, tip) in [("−", "Minimizar"), ("×", "Cerrar (Esc)")] {
            let b = Button::with_label(name);
            b.add_css_class("small");
            b.set_size_request(32, 32);
            b.set_tooltip_text(Some(tip));
            let w = win.downgrade();
            b.connect_clicked(move |_| {
                if let Some(w) = w.upgrade() {
                    if name == "×" {
                        w.close()
                    } else {
                        w.minimize()
                    }
                }
            });
            bar.append(&b);
        }
        let handle = gtk::WindowHandle::new();
        handle.set_child(Some(&bar));
        win.set_titlebar(Some(&handle));
        let body = gtk::Box::new(Vertical, 0);
        win.set_child(Some(&body));
        body.set_margin_start(21);
        body.set_margin_end(21);
        body.set_margin_bottom(22);
        let hero = preview::Preview::new();
        hero.area
            .set_tooltip_text(Some("Vista previa de la RAM · Efecto aproximado"));
        body.append(&hero.area);
        const SIZE: i32 = 29;
        let effects = gtk::Box::new(Horizontal, 1);
        effects.add_css_class("effects");
        effects.set_homogeneous(true);
        effects.set_margin_bottom(14);
        let mut mode = Vec::new();
        for (name, title, _) in rgb::MODES {
            let b = Button::new();
            b.set_child(Some(&icons::effect(name)));
            b.set_size_request(SIZE, SIZE);
            b.set_cursor_from_name(Some("pointer"));
            b.add_css_class("effect");
            b.set_tooltip_text(Some(title));
            b.update_property(&[gtk::accessible::Property::Label(title)]);
            let send = tx.clone();
            b.connect_clicked(move |_| {
                let _ = send.try_send(format!("mode:{name}"));
            });
            effects.append(&b);
            mode.push(b);
        }
        let pair = gtk::Box::new(Horizontal, 4);
        pair.set_halign(gtk::Align::Center);
        pair.set_valign(gtk::Align::Center);
        let first = Button::new();
        let second = Button::new();
        let slot = std::rc::Rc::new(std::cell::Cell::new(false));
        for (idx, b) in [&first, &second].into_iter().enumerate() {
            b.set_tooltip_text(Some(if idx == 0 {
                "Editar primer color"
            } else {
                "Editar segundo color"
            }));
            b.set_size_request(SIZE, SIZE);
            b.add_css_class("chip");
            let state = slot.clone();
            let a = first.downgrade();
            let z = second.downgrade();
            b.connect_clicked(move |_| {
                state.set(idx == 1);
                for (j, button) in [&a, &z].into_iter().enumerate() {
                    if let Some(bb) = button.upgrade() {
                        if j == idx {
                            bb.add_css_class("active")
                        } else {
                            bb.remove_css_class("active")
                        }
                    }
                }
            });
            pair.append(b);
        }

        body.append(&effects);
        let row = gtk::Box::new(Horizontal, 14);
        let on = pill(tx, "on", "Encender", "on");
        on.add_css_class("on");
        row.append(&on);
        row.append(&pill(tx, "off", "Apagar", ""));
        body.append(&row);
        let grid = gtk::Box::builder()
            .orientation(Horizontal)
            .spacing(10)
            .halign(gtk::Align::Center)
            .margin_top(15)
            .margin_bottom(15)
            .build();
        let mut dots = Vec::new();
        for (name, cmd, _) in PALETTE {
            let dot = Button::new();
            dot.set_tooltip_text(Some(name));
            dot.update_property(&[gtk::accessible::Property::Label(name)]);
            let send = tx.clone();
            let active = slot.clone();
            dot.connect_clicked(move |_| {
                let _ = send.try_send(if active.get() {
                    format!("second:{cmd}")
                } else {
                    cmd.into()
                });
            });
            dot.set_size_request(SIZE, SIZE);
            dot.set_cursor_from_name(Some("pointer"));
            dot.add_css_class("swatch");
            dot.add_css_class(&format!("c{cmd}"));
            grid.append(&dot);
            dots.push(dot);
        }
        pair.set_margin_start(6);
        grid.append(&pair);
        body.append(&grid);
        let bottom = gtk::Box::new(Horizontal, 14);
        let night = pill(tx, "240903", "Modo Noche", "moon");
        bottom.append(&night);
        bottom.append(&pill(tx, "scan", "Detectar", "scan"));
        body.append(&bottom);
        let keys = gtk::EventControllerKey::new();
        let weak = win.downgrade();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape
                && let Some(w) = weak.upgrade()
            {
                w.close();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        win.add_controller(keys);
        Self {
            win,
            hero,
            mode,
            pair,
            first,
            second,
            slot,
            dots,
            night,
            pop,
            detail,
            spinner,
            info,
        }
    }
    fn paint(&self, s: &State) {
        for (b, (_, key, _)) in self.dots.iter().zip(PALETTE) {
            if !s.off && rgb::MODES[s.mode].2 == 1 && key == s.color {
                b.add_css_class("chosen")
            } else {
                b.remove_css_class("chosen")
            }
        }
        if !s.off && s.color == "240903" {
            self.night.add_css_class("night")
        } else {
            self.night.remove_css_class("night")
        }
        self.hero.update(s);
        let count = rgb::MODES[s.mode].2;
        for (i, b) in self.mode.iter().enumerate() {
            if i == s.mode {
                b.add_css_class("selected")
            } else {
                b.remove_css_class("selected")
            }
            b.update_state(&[gtk::accessible::State::Pressed(if i == s.mode {
                gtk::AccessibleTristate::True
            } else {
                gtk::AccessibleTristate::False
            })]);
        }
        self.pair.set_visible(count == 2);
        if count != 2 {
            self.slot.set(false);
        }
        for (idx, col, b) in [
            (false, &s.color, &self.first),
            (true, &s.second, &self.second),
        ] {
            let chip = gtk::DrawingArea::builder()
                .content_width(29)
                .content_height(29)
                .build();
            let color = gdk::RGBA::parse(format!("#{col}")).unwrap();
            chip.set_draw_func(move |_, c, w, h| {
                c.set_source_rgba(
                    color.red() as f64,
                    color.green() as f64,
                    color.blue() as f64,
                    1.,
                );
                c.arc(w as f64 / 2., h as f64 / 2., 12., 0., std::f64::consts::TAU);
                c.fill().unwrap();
            });
            b.set_child(Some(&chip));
            if idx == self.slot.get() {
                b.add_css_class("active")
            } else {
                b.remove_css_class("active")
            }
        }
    }
    fn busy(&self, b: bool) {
        self.spinner.set_spinning(b);
    }
    fn message(&self, s: &str, open: bool) {
        self.detail.set_label(s);
        self.info.set_tooltip_text(Some(s));
        if open {
            self.win.present();
            self.pop.popup();
        }
    }
}
enum Job {
    Scan,
    Set(State),
}
async fn controller(ui: Ui, rx: async_channel::Receiver<String>, tx: Sender<String>) {
    let mut desired = State::read();
    ui.paint(&desired);
    let mut names = Vec::new();
    let (done, results) = async_channel::unbounded::<(Job, Result<Vec<String>, String>)>();
    let mut running = false;
    let mut pending = None;
    let mut scan = false;
    let mut applied: Option<State> = None;
    let mut retries = 2;
    let mut quitting = false;
    while let Ok(cmd) = rx.recv().await {
        match cmd.as_str() {
            "show" | "restore" | "retry" => {
                if cmd == "show" {
                    ui.win.present();
                }
                if std::env::var_os("FOCOTRON_CAPTURE").is_some()
                    || running
                    || applied.as_ref() == Some(&desired)
                {
                    continue;
                }
                pending = Some(Job::Set(desired.clone()));
            }
            "quit" => {
                if running {
                    quitting = true;
                    continue;
                }
                ui.win.application().unwrap().quit();
                break;
            }
            "scan" => {
                scan = true;
                if applied.as_ref() != Some(&desired) {
                    pending = Some(Job::Set(desired.clone()));
                }
                ui.message("Buscando luces…", true)
            }
            "done" => {
                let Ok((job, res)) = results.try_recv() else {
                    continue;
                };
                running = false;
                ui.busy(false);
                match res {
                    Ok(list) => {
                        names = list;
                        ui.hero.count(names.len());

                        if let Job::Set(state) = job {
                            applied = Some(state);
                        }
                        let state = match &applied {
                            Some(s) if s.off => "Apagado",
                            Some(s) => rgb::MODES[s.mode].1,
                            None => "Aplicando preferencias…",
                        };
                        ui.message(&format!("{}\n\n{state}", rgb::summary(&names)), false);
                    }
                    Err(e) => {
                        names.clear();
                        applied = None;
                        pending = None;
                        if !ui.win.is_visible() && retries > 0 && !quitting {
                            retries -= 1;
                            let retry = tx.clone();
                            glib::timeout_add_local_once(
                                std::time::Duration::from_secs(5),
                                move || {
                                    let _ = retry.try_send("retry".into());
                                },
                            );
                        }
                        eprintln!("{e}");
                        ui.message(&e, ui.win.is_visible() && !quitting);
                    }
                }
            }
            key if matches!(key, "on" | "off" | "toggle")
                || rgb::hex(key)
                || key.starts_with("mode:")
                || key.starts_with("second:") =>
            {
                // Persist intent before starting or queuing slow hardware work.
                let mut next = desired.clone();
                next.apply(key);
                if let Err(e) = next.save() {
                    ui.message(&format!("No se pudo guardar el cambio: {e}"), true);
                    continue;
                }
                desired = next;
                ui.paint(&desired);
                pending = Some(Job::Set(desired.clone()));
            }
            _ => continue,
        }
        if running {
            continue;
        }
        if quitting && pending.is_none() {
            ui.win.application().unwrap().quit();
            break;
        }
        let job = if scan {
            scan = false;
            Job::Scan
        } else if let Some(j) = pending.take() {
            j
        } else {
            continue;
        };
        running = true;
        if matches!(job, Job::Set(_)) {
            ui.busy(true)
        } else {
            ui.spinner.start()
        }
        let known = names.clone();
        let done = done.clone();
        let tx = tx.clone();
        std::thread::spawn(move || {
            let result = (|| {
                let list = if known.is_empty() || matches!(job, Job::Scan) {
                    rgb::scan()?
                } else {
                    known
                };
                if let Job::Set(s) = &job {
                    rgb::send(&list, s)?
                }
                Ok::<_, String>(list)
            })();
            let _ = done.try_send((job, result));
            let _ = tx.try_send("done".into());
        });
    }
}
fn main() {
    let start = Instant::now();
    // Before GTK creates any threads, honor a renderer set by the user.
    if std::env::var_os("GSK_RENDERER").is_none() {
        unsafe { std::env::set_var("GSK_RENDERER", "cairo") }
    }
    glib::set_prgname(Some("focotron"));
    glib::set_application_name("Lights");
    let app = gtk::Application::builder()
        .application_id("io.github.Maxdesigna7x.Focotron")
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    let (tx, rx) = async_channel::unbounded::<String>();
    let commands = tx.clone();
    app.connect_command_line(move |_, line| {
        let key = line
            .arguments()
            .get(1)
            .map(|v| v.to_string_lossy().into_owned())
            .unwrap_or("show".into());
        if !matches!(
            key.as_str(),
            "show" | "restore" | "on" | "off" | "toggle" | "scan" | "quit"
        ) && !rgb::hex(&key)
            && !rgb::MODES.iter().any(|m| key == format!("mode:{}", m.0))
        {
            return glib::ExitCode::FAILURE;
        }
        let _ = commands.try_send(key);
        glib::ExitCode::SUCCESS
    });
    app.connect_startup(move |app| {
        let ui = Ui::new(app, &tx);
        if let Some(path) = std::env::var_os("FOCOTRON_CAPTURE") {
            ui.win.connect_realize(move |w| {
                let weak = w.downgrade();
                let path = path.clone();
                let once = std::cell::Cell::new(false);
                w.frame_clock().unwrap().connect_after_paint(move |_| {
                    if once.replace(true) {
                        return;
                    }
                    eprintln!("Primer cuadro: {} ms", start.elapsed().as_millis());
                    let w = weak.upgrade().unwrap();
                    let snap = gtk::Snapshot::new();
                    gtk::WidgetPaintable::new(Some(&w)).snapshot(
                        &snap,
                        w.width() as f64,
                        w.height() as f64,
                    );
                    if let Some(node) = snap.to_node() {
                        w.renderer()
                            .unwrap()
                            .render_texture(&node, None)
                            .save_to_png(&path)
                            .unwrap();
                    }
                    w.application().unwrap().quit();
                });
            });
        } else {
            let tray = tray::Tray(tx.clone());
            std::thread::spawn(move || match tray.spawn() {
                Ok(_handle) => std::thread::park(),
                Err(e) => eprintln!("Panel: {e}"),
            });
        }
        glib::MainContext::default().spawn_local(controller(ui, rx.clone(), tx.clone()));
    });
    std::process::exit(app.run().get().into());
}
