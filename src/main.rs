mod art;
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
    hero: Button,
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
            .title("Focotrón")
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
        let hero = action(tx, "toggle", "Alternar luces");
        hero.add_css_class("hero");
        hero.set_child(Some(&art::art("hero")));
        hero.set_margin_top(5);
        hero.set_margin_bottom(7);
        hero.set_halign(gtk::Align::Center);
        body.append(&hero);
        let row = gtk::Box::new(Horizontal, 14);
        let on = pill(tx, "on", "Encender", "on");
        on.add_css_class("on");
        row.append(&on);
        row.append(&pill(tx, "off", "Apagar", ""));
        body.append(&row);
        let grid = gtk::Grid::builder()
            .column_spacing(15)
            .row_spacing(15)
            .margin_top(15)
            .margin_bottom(15)
            .build();
        let mut dots = Vec::new();
        for (i, (name, cmd, _)) in PALETTE.into_iter().enumerate() {
            let dot = action(tx, cmd, name);
            dot.set_size_request(74, 74);
            dot.add_css_class("swatch");
            dot.add_css_class(&format!("c{cmd}"));
            grid.attach(&dot, i as i32 % 4, i as i32 / 4, 1, 1);
            dots.push(dot);
        }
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
            if !s.off && key == s.color {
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
        self.hero.set_tooltip_text(Some(if s.off {
            "Encender luces"
        } else {
            "Apagar luces"
        }));
    }
    fn busy(&self, b: bool) {
        self.spinner.set_spinning(b);
        if b {
            self.hero.add_css_class("busy")
        } else {
            self.hero.remove_css_class("busy")
        }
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
    let mut saved = State::read();
    let mut desired = saved.clone();
    ui.paint(&saved);
    let mut names = Vec::new();
    let (done, results) = async_channel::unbounded::<(Job, Result<Vec<String>, String>)>();
    let mut running = false;
    let mut pending = None;
    let mut scan = false;
    let mut first_show = std::env::var_os("FOCOTRON_CAPTURE").is_none();
    while let Ok(cmd) = rx.recv().await {
        match cmd.as_str() {
            "show" => {
                ui.win.present();
                if !first_show || !names.is_empty() || running {
                    continue;
                }
                first_show = false;
                scan = true;
            }
            "quit" => {
                ui.win.application().unwrap().quit();
                break;
            }
            "scan" => {
                scan = true;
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

                        if let Job::Set(state) = job {
                            saved = state
                        }
                        let state = if saved.off {
                            "Apagado".into()
                        } else {
                            format!("Color  #{}", saved.color)
                        };
                        ui.message(&format!("{}\n\n{state}", rgb::summary(&names)), false);
                    }
                    Err(e) => {
                        names.clear();
                        ui.message(&e, true);
                        if pending.is_none() {
                            desired = saved.clone();
                            ui.paint(&saved)
                        }
                    }
                }
            }
            key if matches!(key, "on" | "off" | "toggle") || rgb::hex(key) => {
                desired.apply(key);
                ui.paint(&desired);
                pending = Some(Job::Set(desired.clone()));
            }
            _ => continue,
        }
        if running {
            continue;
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
    glib::set_application_name("Focotrón");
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
            "show" | "on" | "off" | "toggle" | "scan" | "quit"
        ) && !rgb::hex(&key)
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
