use std::{fs, path::PathBuf, process::Command};

// OpenRGB name, visible name, number of color controls.
pub const MODES: [(&str, &str, usize); 11] = [
    ("Direct", "Color fijo", 1),
    ("Custom", "Degradado", 2),
    ("Color Shift", "Transición", 2),
    ("Color Pulse", "Pulso", 2),
    ("Rainbow Wave", "Onda arcoíris", 0),
    ("Color Wave", "Onda de color", 2),
    ("Visor", "Visor", 2),
    ("Rain", "Lluvia", 2),
    ("Marquee", "Marquesina", 1),
    ("Rainbow", "Arcoíris", 0),
    ("Sequential", "Secuencial", 1),
];
#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub color: String,
    pub off: bool,
    pub mode: usize,
    pub second: String,
}

fn path() -> PathBuf {
    gtk4::glib::user_config_dir().join("Focotron/Focotron.conf")
}
pub fn hex(s: &str) -> bool {
    s.len() == 6 && s.bytes().all(|x| x.is_ascii_hexdigit())
}
impl State {
    pub fn read() -> Self {
        Self::parse(&fs::read_to_string(path()).unwrap_or_default())
    }
    fn parse(s: &str) -> Self {
        Self {
            color: s
                .lines()
                .filter_map(|l| l.strip_prefix("color="))
                .find(|v| hex(v) && *v != "000000")
                .unwrap_or("AB65FF")
                .into(),
            mode: s
                .lines()
                .find_map(|l| l.strip_prefix("mode="))
                .and_then(|n| MODES.iter().position(|m| m.0 == n))
                .unwrap_or_else(|| {
                    if !s.contains("mode=")
                        && s.lines().any(|l| l.strip_prefix("color=").is_some_and(hex))
                    {
                        0
                    } else {
                        4
                    }
                }),
            second: s
                .lines()
                .filter_map(|l| l.strip_prefix("second="))
                .find(|v| hex(v))
                .unwrap_or("42E5ED")
                .into(),
            off: s.lines().any(|l| l == "off=true"),
        }
    }
    pub fn apply(&mut self, key: &str) {
        match key {
            "toggle" => self.off = !self.off,
            "off" | "000000" => self.off = true,
            "on" => self.off = false,
            c if c.starts_with("mode:") => {
                if let Some(i) = MODES.iter().position(|m| m.0 == &c[5..]) {
                    self.mode = i;
                    self.off = false
                }
            }
            c if c.starts_with("second:") && hex(&c[7..]) && MODES[self.mode].2 == 2 => {
                self.second = c[7..].into();
                self.off = false
            }
            c if hex(c) => {
                if MODES[self.mode].2 == 0 || c == "240903" {
                    self.mode = 0;
                }
                self.color = c.to_uppercase();
                self.off = false
            }
            _ => (),
        }
    }
    pub fn save(&self) -> std::io::Result<()> {
        let file = path();
        fs::create_dir_all(file.parent().unwrap())?;
        let tmp = file.with_extension("tmp");
        fs::write(
            &tmp,
            format!(
                "[General]\ncolor={}\noff={}\nmode={}\nsecond={}\n",
                self.color, self.off, MODES[self.mode].0, self.second
            ),
        )?;
        fs::rename(tmp, file)
    }
}
fn run(args: &[&str]) -> Result<String, String> {
    let output = Command::new("timeout")
        .args(["-k", "2", "45", "openrgb"])
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    let out = String::from_utf8_lossy(&output.stdout);
    let msg = format!("{} {}", out, String::from_utf8_lossy(&output.stderr)).to_lowercase();
    if output.status.code() == Some(127) {
        return Err("Instala OpenRGB para controlar las luces.".into());
    }
    if !output.status.success()
        || msg.contains("error:")
        || msg.contains("cannot find device")
        || msg.contains("wrong number of colors")
        || msg.contains("invalid mode")
        || msg.contains("not supported")
    {
        return Err(
            "OpenRGB no completó la operación. Revisa los permisos y pulsa Detectar.".into(),
        );
    }
    Ok(out.into_owned())
}
fn devices(s: &str) -> Vec<String> {
    let mut list = vec![];
    let mut name = "";
    for line in s.lines().map(str::trim) {
        if let Some((i, n)) = line.split_once(": ")
            && i.parse::<usize>().is_ok()
        {
            name = n.trim();
        }
        if let Some(modes) = line.strip_prefix("Modes:")
            && name == "Corsair Vengeance RGB Pro DDR4"
            && MODES.iter().all(|m| {
                modes
                    .replace(['[', ']'], "")
                    .split('\'')
                    .any(|part| part == m.0 || part.split_whitespace().any(|w| w == m.0))
            })
        {
            list.push(name.to_string());
        }
    }
    list
}
pub fn scan() -> Result<Vec<String>, String> {
    let names = devices(&run(&["--list-detailed"])?);
    if names.is_empty() {
        Err("No se encontró RAM Corsair compatible con estos modos. Revisa OpenRGB e I²C.".into())
    } else {
        Ok(names)
    }
}
pub fn gradient(a: &str, b: &str, i: usize) -> String {
    let channel = |k: usize| {
        let byte = |v: &str| u8::from_str_radix(&v[k..k + 2], 16).unwrap() as usize;
        (byte(a) * (9 - i) + byte(b) * i + 4) / 9
    };
    format!("{:02X}{:02X}{:02X}", channel(0), channel(2), channel(4))
}
fn effect(s: &State) -> (&'static str, Option<String>) {
    if s.off {
        return ("Direct", Some("000000".into()));
    }
    let (name, _, count) = MODES[s.mode];
    let colors = match (name, count) {
        ("Custom", _) => Some(
            (0..10)
                .map(|i| gradient(&s.color, &s.second, i))
                .collect::<Vec<_>>()
                .join(","),
        ),
        (_, 0) => None,
        (_, 2) => Some(format!("{},{}", s.color, s.second)),
        _ => Some(s.color.clone()),
    };
    (name, colors)
}
pub fn send(names: &[String], state: &State) -> Result<(), String> {
    let n = names.first().ok_or("Pulsa Detectar antes de continuar.")?;
    let (name, colors) = effect(state);
    let mut args = vec!["--device", n.as_str(), "--mode", name];
    if let Some(c) = &colors {
        args.extend(["--color", c]);
    }
    run(&args).map(|_| ())
}
pub fn summary(names: &[String]) -> String {
    format!("{} × {}", names.len(), names[0])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_and_migration() {
        let default = State::parse("");
        assert!(!default.off);
        assert_eq!(effect(&default), ("Rainbow Wave", None));
        let old = State::parse("color=123456\noff=true");
        assert!(old.off);
        assert_eq!(old.mode, 0);
        let restored = State::parse("color=123456\nsecond=FEDCBA\nmode=Visor\noff=false");
        assert_eq!(effect(&restored), ("Visor", Some("123456,FEDCBA".into())));
    }
    #[test]
    fn modes() {
        let mut s = State {
            off: false,
            color: "FF0000".into(),
            second: "0000FF".into(),
            mode: 0,
        };
        for (n, _, count) in MODES {
            s.apply(&format!("mode:{n}"));
            let (m, c) = effect(&s);
            assert_eq!(n, m);
            assert_eq!(
                c.map(|v| v.split(',').count()).unwrap_or(0),
                if n == "Custom" { 10 } else { count }
            );
            s.apply("off");
            assert_eq!(effect(&s), ("Direct", Some("000000".into())));
            s.apply("toggle");
            assert_eq!(effect(&s).0, n);
        }
    }
    #[test]
    fn ram_only() {
        let modes = "Modes: [Direct] Custom 'Color Shift' 'Color Pulse' 'Rainbow Wave' 'Color Wave' Visor Rain Marquee Rainbow Sequential";
        assert_eq!(
            devices(&format!(
                "0: Corsair Vengeance RGB Pro DDR4\n {modes}\n1: B660M DS3H DDR4\n {modes}"
            ))
            .len(),
            1
        );
    }
}
