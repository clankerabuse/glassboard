# Glassboard

Draw over your desktop with a transparent whiteboard for Windows and Wayland.

**[Download Glassboard for Windows x64](https://github.com/clankerabuse/glassboard/releases/download/windows-v0.1.0/Glassboard-0.1.0-win-x64-unsigned.exe)** and run the EXE directly. This release is unsigned, so Windows may show a SmartScreen warning. See the [Windows guide](#windows-native-rust-port) for controls and build instructions.

## Wayland requirements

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

## Wayland usage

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

## Windows-native Rust port

To run from source, use the stable Windows MSVC Rust toolchain.

```powershell
cargo run --release
```

The floating toolbar starts near the top center in **Click** mode. Click the dots
to collapse or expand it, or drag them to move it in either state. Hover over
the dots to see the direction arrow. Choose the pen or a swatch to
annotate, the eraser to remove ink, and the pointer to work through the overlay.
Click a swatch and leave the pointer on it briefly to open the picker.
Pick a preset, or drag
the hue strip and saturation/value square and click **Use color**. Hover over
anywhere from − to + to open the slider. It stays open as you click −/+.
The pen and eraser remember separate sizes. The wheel also works.
Click the size number to type a width (pen 1–24, eraser 1–128), or click
the hex field in a color popup to type or paste RGB or RRGGBB with an optional
`#`. Press Enter to apply or Escape to cancel. Invalid entries appear in red.

Hover over the board icon just after redo to
choose a light or dark preview. Click the icon or press B to toggle between
transparent and your last selection (dark on first launch). The eye toggles ink
visibility. **×** exits and discards unsaved marks.

Open the folder next to **×** or press **Ctrl+O** to browse saved boards.
**Save** or **Ctrl+S** prompts for a name on first save. Enter a name and
press Enter. Subsequent saves update the active board, highlighted in blue.
Use **Save as** or **Ctrl+Shift+S** to create a separate copy and work on it.
Click a preview to load editable strokes and background. Use the pencil
to rename a board, or the trash icon to delete it after confirmation.
Renaming preserves the saved strokes. Escape cancels name entry.
Transparent boards use a gray preview background. Desktop contents are
never part of the snapshot.

On exit, Glassboard remembers the four colors, selected swatch, tool sizes,
last board color and toolbar position in `%LOCALAPPDATA%\Glassboard\settings.json`.
Boards are stored in the adjacent `Boards` folder. These Windows JSON
files use a different format from the Wayland app's `.glassboard` files.

While Glassboard has focus, use D to switch modes, P/E for pen and eraser,
1–4 for colors, B for backgrounds, Ctrl+Z/Y for undo/redo and Ctrl+Backspace
to clear. Esc closes the board, then leaves drawing mode, then quits.
Tray controls and pressure-sensitive stylus input are still pending.
