# Glassboard

Draw directly over Windows apps, then switch back to clicking through your notes. For a blank canvas, choose a light or dark board.

![Glassboard preview](preview.gif)

Choose how you want to use Glassboard:

- **[Portable EXE](https://github.com/clankerabuse/glassboard/releases/download/windows-v0.1.0/Glassboard.exe)** — download and run it directly. Nothing is installed.
- **[Windows installer](https://github.com/clankerabuse/glassboard/releases/download/windows-v0.1.0/Glassboard-Installer.msix)** — open the MSIX to install Glassboard in Windows. It adds Glassboard to your installed apps and Start menu.

[Release notes and checksums](https://github.com/clankerabuse/glassboard/releases/tag/windows-v0.1.0)

The portable EXE and installer are unsigned, so Windows may show a SmartScreen or package trust warning.

## Quick start

The floating toolbar opens near the top center of your screen in **Click** mode. Drag the dots to move it or click them to collapse and expand it.

1. Select the **pen** or a color swatch to draw. Select the **eraser** to remove strokes.
2. Select the **pointer** to use the apps underneath your drawing. The **eye** hides or shows your marks.
3. Hover over the **board** icon to choose a light or dark background. Press **B** to switch between that background and your desktop.
4. Press **Ctrl+S** to save before closing. **×** quits and discards unsaved changes.

## Colors and sizes

Click a swatch and keep the pointer over it briefly to open the color picker. Choose a preset, adjust the hue and shade, or enter a three- or six-digit hex color. Select **Use color** to apply it.

Use the mouse wheel or hover over the size controls to reveal the slider. Click the number to enter a width. The pen (1–24) and eraser (1–128) remember their sizes separately.

## Saved boards

Press **Ctrl+S** and enter a name. Saving again updates the active board, highlighted in blue. Use **Ctrl+Shift+S** to work on a copy.

Open the folder icon or press **Ctrl+O** to browse boards. Click a preview to resume drawing, the pencil to rename, or the trash icon to delete. Boards save editable strokes and the background without capturing your desktop.

Glassboard stores boards in `%LOCALAPPDATA%\Glassboard\Boards` and preferences in `%LOCALAPPDATA%\Glassboard\settings.json`.

## Keyboard shortcuts

These shortcuts work while Glassboard has focus.

| Key | Action |
| --- | --- |
| D | Switch between clicking and drawing |
| P / E | Select pen or eraser |
| 1–4 | Select a color |
| B | Toggle the board background |
| Ctrl+Z / Ctrl+Y | Undo or redo |
| Ctrl+Backspace | Clear all marks |
| Ctrl+S / Ctrl+Shift+S | Save or save as |
| Ctrl+O | Browse saved boards |
| Esc | Close the board, then leave drawing mode, then quit on successive presses |

## Build from source

On Windows x64 with the stable Rust MSVC toolchain, run the following from the repository root.

```powershell
cargo run --release --locked
```

See [Distributing Glassboard for Windows](WINDOWS-RELEASE.md) for packaging and signing instructions.
