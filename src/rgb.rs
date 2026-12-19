use std::{fs, path::PathBuf, process::Command};

#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub color: String,
    pub off: bool,
}

fn path() -> PathBuf {
    gtk4::glib::user_config_dir().join("Focotron/Focotron.conf")
}
pub fn hex(s: &str) -> bool {
    s.len() == 6 && s.bytes().all(|x| x.is_ascii_hexdigit())
}
impl State {
    pub fn read() -> Self {
        let s = fs::read_to_string(path()).unwrap_or_default();
        Self {
            color: s
                .lines()
                .filter_map(|l| l.strip_prefix("color="))
                .find(|v| hex(v) && *v != "000000")
                .unwrap_or("AB65FF")
                .into(),
            off: s.lines().any(|l| l == "off=true"),
        }
    }
    pub fn apply(&mut self, key: &str) {
        match key {
            "toggle" => self.off = !self.off,
            "off" | "000000" => self.off = true,
            "on" => self.off = false,
            c if hex(c) => {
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
            format!("[General]\ncolor={}\noff={}\n", self.color, self.off),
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
    if !output.status.success() || msg.contains("error:") || msg.contains("cannot find device") {
        return Err(
            "OpenRGB no completó la operación. Revisa los permisos y pulsa Detectar.".into(),
        );
    }
    Ok(out.into_owned())
}
fn devices(s: &str) -> Vec<String> {
    s.lines()
        .filter_map(|l| l.trim().split_once(": "))
        .filter(|(i, n)| {
            i.parse::<usize>().is_ok()
                && [
                    "vengeance rgb",
                    "dominator platinum rgb",
                    "corsair dram",
                    "b660m ds3h",
                    "gigabyte rgb fusion",
                    "it5702",
                ]
                .iter()
                .any(|key| n.to_lowercase().contains(key))
        })
        .map(|(_, n)| n.trim().to_owned())
        .collect()
}
pub fn scan() -> Result<Vec<String>, String> {
    let names = devices(&run(&["--list-devices"])?);
    if names.is_empty() {
        Err("Sin luces compatibles. Revisa el acceso de OpenRGB a USB e I²C.".into())
    } else {
        Ok(names)
    }
}
pub fn send(names: &[String], state: &State) -> Result<(), String> {
    let mut args = vec![];
    for (i, n) in names.iter().enumerate() {
        if !names[..i].contains(n) {
            args.extend([
                "--device",
                n.as_str(),
                "--color",
                if state.off { "000000" } else { &state.color },
            ]);
        }
    }
    if args.is_empty() {
        return Err("Pulsa Detectar antes de continuar.".into());
    }
    run(&args)?;
    state
        .save()
        .map_err(|_| "No se pudieron guardar las preferencias.".into())
}
pub fn summary(names: &[String]) -> String {
    names
        .iter()
        .enumerate()
        .filter(|(i, n)| !names[..*i].contains(n))
        .map(|(_, n)| format!("{} × {}", names.iter().filter(|x| *x == n).count(), n))
        .collect::<Vec<_>>()
        .join("\n")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filter() {
        let list = devices(
            "0: Corsair Vengeance RGB Pro DDR4\n1: Corsair Vengeance RGB Pro DDR4\n2: Keyboard\n3: B660M DS3H DDR4",
        );
        assert_eq!(
            summary(&list),
            "2 × Corsair Vengeance RGB Pro DDR4\n1 × B660M DS3H DDR4"
        );
    }
    #[test]
    fn toggle() {
        let mut s = State {
            color: "AB65FF".into(),
            off: true,
        };
        for c in ["fa0123", "off", "toggle", "invalid"] {
            s.apply(c)
        }
        assert!(!s.off);
        assert_eq!(s.color, "FA0123");
    }
}
