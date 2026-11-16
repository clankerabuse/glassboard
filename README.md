# Glassboard

Transparent overlay whiteboard for Wayland: draw over your desktop while still
seeing everything underneath.

## Requirements

```bash
sudo pacman -S python python-gobject python-cairo gtk3 gtk-layer-shell libayatana-appindicator
```

Glassboard needs a Python that can `import gi`, so if `python3` comes from
mise/pyenv/asdf, build the venv from the distro interpreter:

```bash
/usr/bin/python3 -m venv --system-site-packages .venv
.venv/bin/pip install -e .
.venv/bin/glassboard
```

For the app menu: `install -Dm644 glassboard.desktop ~/.local/share/applications/`.
It is single-instance, so pinning it just re-shows the overlay.

## Use

Floating toolbar, dragged by its handle: **Click** lets the mouse pass through
to apps, **Draw** inks on the glass, **Board** pops up a solid white/black board.
Pen and eraser with three swatches (right-click one for a colour wheel), size
slider, undo, clear, hide markings, save/load `.glassboard` files, and a tray
icon with Show/Hide/Quit.

Shortcuts in Draw mode: `D` click/draw, `B` board, `P` pen, `E` eraser, wheel for
size, `Ctrl+Z` undo, `Ctrl+Backspace` clear. `Esc` retracts the board, then
returns to Click, then hides to the tray.

Stylus pressure scales stroke width. Barrel button 2 toggles pen/eraser (hold and
move left/right to cycle colours); button 3 sizes the pen by drag distance from
the press point.

Tested against KWin Wayland and Hyprland (Omarchy) with `wlr-layer-shell`.
