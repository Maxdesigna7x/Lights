"""Registrar o quitar el atajo de Focotrón en GNOME."""
from pathlib import Path
import sys
from gi.repository import Gio

schema = "org.gnome.settings-daemon.plugins.media-keys"
settings = Gio.Settings.new(schema)
key = "custom-keybindings"
paths = list(settings.get_strv(key))
path = "/org/gnome/settings-daemon/plugins/media-keys/custom-keybindings/focotron/"
shortcut = Gio.Settings.new_with_path(schema+".custom-keybinding", path)
if "--remove" in sys.argv:
    settings.set_strv(key, [entry for entry in paths if entry != path])
    for field in ("name", "command", "binding"):
        shortcut.reset(field)
else:
    shortcut.set_string("name", "Focotrón · Alternar luces")
    shortcut.set_string("command", f'"{Path.home()}/.local/share/focotron/focotron" toggle')
    shortcut.set_string("binding", "<Control><Alt>l")
    if path not in paths:
        settings.set_strv(key, paths+[path])
Gio.Settings.sync()
