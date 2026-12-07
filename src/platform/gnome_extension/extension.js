// Installed by codeclock: answers which window has focus over D-Bus.
//
// GNOME on Wayland does not let apps see the focused window, so this extension exports
// one method on GNOME Shell's own bus connection. codeclock calls it on org.gnome.Shell,
// which only GNOME Shell can own.

import Gio from 'gi://Gio';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

const PATH = '/io/github/tugapse/Codeclock';
const IFACE = `
<node>
  <interface name="io.github.tugapse.Codeclock.Focus">
    <method name="FocusedWindow">
      <arg type="s" direction="out" name="title"/>
      <arg type="s" direction="out" name="class"/>
      <arg type="u" direction="out" name="pid"/>
    </method>
  </interface>
</node>`;

export default class CodeclockExtension extends Extension {
    enable() {
        this._dbus = Gio.DBusExportedObject.wrapJSObject(IFACE, this);
        this._dbus.export(Gio.DBus.session, PATH);
    }

    disable() {
        this._dbus?.unexport();
        this._dbus = null;
    }

    FocusedWindow() {
        const w = global.display.focus_window;
        if (!w)
            return ['', '', 0];
        const pid = w.get_pid();
        return [w.get_title() ?? '', w.get_wm_class() ?? '', pid > 0 ? pid : 0];
    }
}
