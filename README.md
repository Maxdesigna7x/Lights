<img src="focotron.png" alt="Foco con lentes oscuros" width="112">

# Focotrón

Control de luces internas para Linux con Qt 6 y OpenRGB. Probado en Arch Linux con GNOME, tres Corsair Vengeance RGB Pro DDR4 y una Gigabyte B660M DS3H DDR4.

![Ventana de Focotrón](ventana.png)

## Uso

Abre **Focotrón** desde Aplicaciones. Elige un color o pulsa **Apagar**. **Encender** recupera el último color sólido enviado desde la app (violeta al inicio). El modo noche aplica un ámbar tenue. Los efectos animados anteriores no se restauran.

En GNOME con AppIndicator, el menú del panel permite controlar las luces incluso tras cerrar la ventana. Usa **Salir** para terminar. La app se inicia bajo demanda. La orden de alternar usa el último estado guardado y puede desincronizarse si otro programa modifica las luces.

El filtro de nombres en `main.cpp` selecciona memorias Corsair y placas compatibles con el equipo de referencia. Comprueba los nombres con `openrgb --list-devices`. Pulsa **Detectar** después de cambiar los dispositivos. Los mensajes de envío indican el resultado del proceso de OpenRGB. No hay confirmación óptica. La app no cambia el tamaño de las zonas ARGB ni la velocidad de los ventiladores.

## Instalar en Arch Linux

```bash
sudo pacman -S --needed gcc pkgconf qt6-base openrgb
sudo modprobe i2c-dev
sudo udevadm trigger --subsystem-match=hidraw
sudo udevadm trigger --subsystem-match=i2c-dev
./install.sh
```

Usa la aplicación como usuario normal. Si faltan dispositivos, revisa los permisos de OpenRGB y vuelve a iniciar sesión. El paquete de Arch incluye reglas udev y la carga del módulo i2c-dev.

Para agregar **Ctrl + Alt + L** en GNOME, comprueba que esté libre y ejecuta `python shortcut.py` con python-gobject instalado. Para quitarlo usa `python shortcut.py --remove`.

## Terminal

```bash
~/.local/share/focotron/focotron off
~/.local/share/focotron/focotron on
~/.local/share/focotron/focotron toggle
~/.local/share/focotron/focotron FF76CC
```

Los comandos se envían a una sola instancia por un socket de la sesión. Si hay una operación en curso se conserva la última petición pendiente.

## Desinstalar

Sal desde el panel y quita el atajo. Elimina la carpeta `~/.local/share/focotron` y el lanzador `~/.local/share/applications/focotron.desktop`. Las preferencias se guardan en `~/.config/Focotron/Focotron.conf`.
