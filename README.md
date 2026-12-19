<img src="focotron.png" alt="Icono de Lights" width="92">

# Lights

Control de iluminación de memorias Corsair Vengeance RGB Pro DDR4 para Linux, escrito en Rust con GTK4 y OpenRGB. La ventana sigue el diseño de [Calculadora](https://github.com/Maxdesigna7x/calculadora).

![Ventana de Lights](ventana.png)

## Uso

- El dibujo superior muestra una aproximación animada de la última selección. Los tres módulos se controlan juntos. La app no recibe telemetría en vivo de cada LED.
- Pasa el cursor sobre cada icono para ver su nombre. El contorno verde señala la selección. La fila ofrece Color fijo, Degradado, Transición, Pulso, Onda arcoíris, Onda de color, Visor, Lluvia, Marquesina, Arcoíris y Secuencial. Degradado usa el modo Custom con diez colores interpolados.
- En efectos de dos colores, pulsa uno de los dos círculos pequeños junto al blanco y luego un color de la paleta. En los dos modos arcoíris, pulsar un color cambia a Color fijo.
- **Encender** recupera el efecto guardado. **Apagar** envía negro. **Modo Noche** selecciona ámbar tenue. Usa **Ctrl + Alt + L** para alternar si configuraste el atajo en GNOME.
- **Detectar** busca luces y muestra la lista. El foco pequeño de arriba permite consultar el estado guardado. OpenRGB trabaja en segundo plano y puede tardar varios segundos.
- Cerrar o pulsar Esc oculta la ventana. Para salir, usa el menú del panel con AppIndicator o el comando `quit`.

Lights guarda el encendido, el modo y ambos colores al seleccionarlos en `~/.config/Focotron/Focotron.conf`. Al arrancar, vuelve a aplicar esa selección. Si no hay preferencias, usa Onda arcoíris. El instalador crea `~/.config/autostart/lights.desktop` para restaurar la iluminación sin abrir la ventana al iniciar sesión. Puedes desactivar esa entrada desde las preferencias de inicio de tu escritorio. Los cambios realizados desde otras aplicaciones pueden diferir de la vista previa. Las órdenes se limitan a los módulos de memoria compatibles. La placa base, el procesador y los ventiladores quedan fuera del control de Lights.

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
"$app" "mode:Rainbow Wave"
"$app" scan
"$app" quit
```

GTK dirige las órdenes a una sola instancia por sesión. Para probar el código ejecuta `cargo test --release --locked`. Con la aplicación cerrada, `FOCOTRON_CAPTURE=ventana.png target/release/focotron` guarda el primer cuadro sin iniciar la detección.

Para desinstalar, sal de la aplicación, elimina el atajo y borra el archivo `~/.config/autostart/lights.desktop`, la carpeta `~/.local/share/focotron`, el lanzador `~/.local/share/applications/io.github.Maxdesigna7x.Focotron.desktop` y el icono `~/.local/share/icons/hicolor/scalable/apps/focotron.svg`.
