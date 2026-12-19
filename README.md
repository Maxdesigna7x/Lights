<img src="focotron.png" alt="Icono de Focotrón" width="92">

# Focotrón

Control de iluminación interna para Linux, escrito en Rust con GTK4 y OpenRGB. La ventana sigue el diseño de [Calculadora](https://github.com/Maxdesigna7x/calculadora).

![Ventana de Focotrón](ventana.png)

## Uso

- Pulsa el foco central o usa **Ctrl + Alt + L** si configuraste el atajo en GNOME.
- **Encender** recupera el último color sólido enviado. **Apagar** envía negro. **Modo Noche** selecciona ámbar tenue.
- Los siete círculos aplican colores. Si pulsas varias veces durante un cambio, se conserva la última selección pendiente.
- **Detectar** busca luces y muestra la lista. El foco pequeño de arriba permite consultar el estado guardado. OpenRGB trabaja en segundo plano y puede tardar varios segundos.
- Cerrar o pulsar Esc oculta la ventana. Para salir, usa el menú del panel con AppIndicator o el comando `quit`.

La app conserva las preferencias de la versión anterior en `~/.config/Focotron/Focotron.conf`. El estado refleja las órdenes enviadas, no cambios hechos desde otras apps. No restaura animaciones ni ajusta ventiladores o tamaños de zonas ARGB. El filtro en `src/rgb.rs` admite las familias Corsair y Gigabyte del equipo de referencia.

## Arch Linux

```sh
sudo pacman -S --needed rust gtk4 pkgconf base-devel openrgb
sudo modprobe i2c-dev
./install.sh
```

Si ya tienes Rust mediante rustup, omite el paquete rust. Ejecuta la app como usuario normal. Comprueba permisos y dispositivos con `openrgb --list-devices`. Para registrar el atajo en GNOME, instala python-gobject y ejecuta `python shortcut.py`. Para quitarlo usa `python shortcut.py --remove`.

## Comandos

```sh
app="$HOME/.local/share/focotron/focotron"
"$app" toggle
"$app" on
"$app" off
"$app" FF76CC
"$app" scan
"$app" quit
```

GTK dirige las órdenes a una sola instancia por sesión. Para probar el código ejecuta `cargo test --release --locked`. Con la aplicación cerrada, `FOCOTRON_CAPTURE=ventana.png target/release/focotron` guarda el primer cuadro sin iniciar la detección.

Para desinstalar, sal de la aplicación, elimina el atajo y borra la carpeta `~/.local/share/focotron`, el lanzador `~/.local/share/applications/focotron.desktop` y el icono `~/.local/share/icons/hicolor/512x512/apps/focotron.png`.
