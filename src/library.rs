use super::*;
use canvas::Board;
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
use toolbar::{pill, text};

fn root() -> Result<PathBuf> {
    std::env::var_os("LOCALAPPDATA")
        .map(|dir| PathBuf::from(dir).join("Glassboard"))
        .ok_or_else(|| Error::other("Local AppData unavailable"))
}
fn write_json(path: &Path, value: &impl serde::Serialize) -> Result<()> {
    let tmp = path.with_extension("tmp");
    let mut file = fs::File::create(&tmp)?;
    file.write_all(&serde_json::to_vec(value)?)?;
    file.sync_all()?;
    drop(file);
    fs::rename(tmp, path)
}
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Settings {
    pub colors: [u32; 4],
    pub color: usize,
    pub sizes: [i32; 2],
    pub position: (i32, i32),
    pub last_board: usize,
}
impl Settings {
    pub unsafe fn load(width: i32) -> Self {
        let mut prefs = root()
            .ok()
            .and_then(|dir| fs::read(dir.join("settings.json")).ok())
            .and_then(|data| serde_json::from_slice::<Self>(&data).ok())
            .unwrap_or(Self {
                colors: COLORS,
                color: 0,
                sizes: [6, 36],
                position: (((GetSystemMetrics(SM_CXSCREEN) - width) / 2).max(0), 32),
                last_board: 1,
            });
        prefs.color = prefs.color.min(3);
        prefs.colors = prefs.colors.map(|c| c | 0xff000000);
        prefs.sizes = [prefs.sizes[0].clamp(1, 24), prefs.sizes[1].clamp(1, 128)];
        prefs.last_board = prefs.last_board.clamp(1, 2);
        let (x, y) = prefs.position;
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as _,
            ..Default::default()
        };
        if GetMonitorInfoW(
            MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONEAREST),
            &mut info,
        ) != 0
        {
            let r = info.rcWork;
            prefs.position = (
                x.min(r.right - width).max(r.left),
                y.min(r.bottom - toolbar::HEIGHT).max(r.top),
            );
        }
        prefs
    }
}
impl App {
    pub unsafe fn save_settings(&self) -> Result<()> {
        let dir = root()?;
        fs::create_dir_all(&dir)?;
        let mut rect = RECT::default();
        if GetWindowRect(self.bar, &mut rect) == 0 {
            return Err(Error::last_os_error());
        }
        write_json(
            &dir.join("settings.json"),
            &Settings {
                colors: self.colors,
                color: self.color,
                sizes: self.sizes,
                position: (rect.left, rect.top),
                last_board: self.last_board,
            },
        )
    }
}
pub const PANEL: usize = 19;
pub const WIDTH: i32 = 416;
pub const HEIGHT: i32 = 362;
const W: i32 = 176;
const H: i32 = 88;
const WHITE: u32 = 0xf7f8ff;
const BLUE: u32 = 0x2085fa;
struct Card {
    label: String,
    image: Vec<u32>,
}
#[derive(Clone, Copy)]
enum Pending {
    Delete(usize),
    Replace(usize),
}
#[derive(Clone, Copy)]
enum Naming {
    New,
    Rename(usize),
}
#[derive(Default)]
pub struct Library {
    current: Option<PathBuf>,
    naming: Option<Naming>,
    paths: Vec<PathBuf>,
    cards: Vec<Card>,
    page: usize,
    pending: Option<Pending>,
    status: &'static str,
}
fn read(path: &Path) -> Result<Board> {
    let board: Board = serde_json::from_slice(&fs::read(path)?)?;
    board.validate()?;
    Ok(board)
}
impl Library {
    fn refresh(&mut self) -> Result<()> {
        self.pending = None;
        self.paths.clear();
        self.cards.clear();
        let dir = root()?.join("Boards");
        fs::create_dir_all(&dir)?;
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name.starts_with("board-") && name.ends_with(".json") && entry.file_type()?.is_file()
            {
                self.paths.push(entry.path())
            }
        }
        self.paths.sort_unstable_by(|a, b| b.cmp(a));
        self.page = self.page.min(self.paths.len().saturating_sub(1) / 4);
        for path in self.paths.iter().skip(self.page * 4).take(4) {
            self.cards.push(match read(path) {
                Ok(board) => Card {
                    label: board.label.clone(),
                    image: board.thumbnail(W, H),
                },
                Err(_) => Card {
                    label: "Unreadable".into(),
                    image: vec![],
                },
            });
        }
        Ok(())
    }
}
impl App {
    pub unsafe fn open_library(&mut self, save: bool) {
        self.dismiss();
        self.library.page = 0;
        self.library.status = "";
        if self.library.refresh().is_err() {
            self.library.status = "Cannot open folder"
        }
        self.open_popup(PANEL);
        if save {
            self.save_current()
        }
    }
    pub unsafe fn save_as(&mut self) {
        self.open_library(false);
        self.start_name(Naming::New);
    }
    unsafe fn start_name(&mut self, action: Naming) {
        self.library.pending = None;
        self.library.naming = Some(action);
        self.begin_edit(PANEL);
        InvalidateRect(self.popup, null(), 0);
    }
    pub fn initial_name(&self) -> String {
        match self.library.naming {
            Some(Naming::Rename(i)) => self.library.cards[i % 4].label.clone(),
            _ => format!("Board {}", self.library.paths.len() + 1),
        }
    }
    pub unsafe fn submit_name(&mut self, name: Option<String>) {
        let Some(action) = self.library.naming.take() else {
            return;
        };
        if let Some(label) = name {
            let result = (|| -> Result<()> {
                match action {
                    Naming::New => {
                        let stamp = std::time::SystemTime::now()
                            .duration_since(std::time::UNIX_EPOCH)
                            .map_err(Error::other)?
                            .as_nanos();
                        let path = root()?.join("Boards").join(format!("board-{stamp}.json"));
                        if path.exists() {
                            return Err(Error::other("Duplicate board ID"));
                        }
                        write_json(&path, &self.canvas.snapshot(label))?;
                        self.library.current = Some(path);
                        self.library.page = 0;
                        self.canvas.dirty = false;
                    }
                    Naming::Rename(i) => {
                        let path = &self.library.paths[i];
                        let mut board = read(path)?;
                        board.label = label;
                        write_json(path, &board)?;
                    }
                }
                Ok(())
            })();
            self.library.status = if result.is_err() {
                "Could not save"
            } else if self.library.refresh().is_err() {
                "Refresh failed"
            } else {
                "Saved"
            };
        }
        InvalidateRect(self.popup, null(), 0);
    }
    unsafe fn save_current(&mut self) {
        let Some(path) = self.library.current.as_ref() else {
            self.start_name(Naming::New);
            return;
        };
        let Some(index) = self.library.paths.iter().position(|p| p == path) else {
            self.library.current = None;
            self.start_name(Naming::New);
            return;
        };
        if read(path)
            .and_then(|old| write_json(path, &self.canvas.snapshot(old.label)))
            .is_err()
        {
            self.library.status = "Save failed";
            return;
        }
        self.canvas.dirty = false;
        self.library.page = index / 4;
        self.library.status = if self.library.refresh().is_ok() {
            "Saved"
        } else {
            "Refresh failed"
        };
    }
    unsafe fn load_board(&mut self, index: usize) {
        match read(&self.library.paths[index]) {
            Ok(board) => {
                self.library.current = Some(self.library.paths[index].clone());
                self.canvas.restore(board);
                if self.canvas.board != 0 {
                    self.last_board = self.canvas.board
                }
                self.command(2);
            }
            Err(_) => self.library.status = "Cannot load board",
        }
    }
    pub unsafe fn library_click(&mut self, (x, y): (i32, i32)) {
        self.library.status = "";
        if let Some(action) = self.library.pending {
            if (316..352).contains(&y) {
                if (190..278).contains(&x) {
                    self.library.pending = None
                }
                if (284..404).contains(&x) {
                    self.library.pending = None;
                    match action {
                        Pending::Delete(i) => {
                            self.library.status = if fs::remove_file(&self.library.paths[i])
                                .is_err()
                            {
                                "Delete failed"
                            } else {
                                if self.library.current.as_ref() == Some(&self.library.paths[i]) {
                                    self.library.current = None;
                                    self.canvas.dirty = true;
                                }
                                if self.library.refresh().is_err() {
                                    "Refresh failed"
                                } else {
                                    "Deleted"
                                }
                            };
                        }
                        Pending::Replace(i) => self.load_board(i),
                    }
                }
            }
        } else if (8..46).contains(&y) && (370..410).contains(&x) {
            self.dismiss()
        } else if (8..46).contains(&y) && (186..265).contains(&x) {
            self.save_current()
        } else if (8..46).contains(&y) && (270..365).contains(&x) {
            self.start_name(Naming::New)
        } else if (316..352).contains(&y) {
            if (264..302).contains(&x) && self.library.page > 0 {
                self.library.page -= 1
            } else if (366..404).contains(&x)
                && (self.library.page + 1) * 4 < self.library.paths.len()
            {
                self.library.page += 1
            }
            if self.library.refresh().is_err() {
                self.library.status = "Refresh failed"
            }
        } else {
            for i in 0..self.library.cards.len() {
                let (a, b) = card_origin(i);
                if (a..a + 188).contains(&x) && (b..b + 124).contains(&y) {
                    let index = self.library.page * 4 + i;
                    if x >= a + 152 && y >= b + 94 {
                        self.library.pending = Some(Pending::Delete(index))
                    } else if x >= a + 124 && y >= b + 94 {
                        self.start_name(Naming::Rename(index))
                    } else if self.canvas.dirty {
                        self.library.pending = Some(Pending::Replace(index))
                    } else {
                        self.load_board(index)
                    }
                    break;
                }
            }
        }
        InvalidateRect(self.popup, null(), 0);
    }
}
fn card_origin(i: usize) -> (i32, i32) {
    (14 + 200 * (i as i32 % 2), 52 + 132 * (i as i32 / 2))
}

pub unsafe fn paint(app: &App, dc: HDC) {
    let lib = &app.library;
    text(dc, 79, 26, "Saved boards", 18, WHITE, false);
    pill(dc, 186, 10, 78, 32, 32, BLUE);
    text(dc, 225, 26, "Save", 14, WHITE, false);
    pill(dc, 270, 10, 94, 32, 32, 0x495265);
    text(dc, 317, 26, "Save as…", 14, WHITE, false);
    text(dc, 388, 26, "\u{e711}", 15, WHITE, true);
    if lib.cards.is_empty() {
        text(dc, 208, 162, "No saved boards", 18, WHITE, false);
        text(dc, 208, 192, "Click Save to start", 13, 0xd2d8e4, false);
    }
    for (i, card) in lib.cards.iter().enumerate() {
        let (x, y) = card_origin(i);
        let selected =
            matches!(lib.pending,Some(Pending::Delete(j)|Pending::Replace(j)) if j==lib.page*4+i);
        pill(
            dc,
            x,
            y,
            188,
            124,
            20,
            if selected || lib.current.as_ref() == lib.paths.get(lib.page * 4 + i) {
                0x39649c
            } else {
                0x363c49
            },
        );
        if !card.image.is_empty() {
            let info = BITMAPINFO {
                bmiHeader: BITMAPINFOHEADER {
                    biSize: size_of::<BITMAPINFOHEADER>() as _,
                    biWidth: W,
                    biHeight: -H,
                    biPlanes: 1,
                    biBitCount: 32,
                    ..Default::default()
                },
                ..Default::default()
            };
            StretchDIBits(
                dc,
                x + 6,
                y + 6,
                W,
                H,
                0,
                0,
                W,
                H,
                card.image.as_ptr().cast(),
                &info,
                DIB_RGB_COLORS,
                SRCCOPY,
            );
        }
        let state = SaveDC(dc);
        IntersectClipRect(dc, x + 4, y + 94, x + 124, y + 124);
        let mut label = card.label.chars().take(15).collect::<String>();
        if card.label.chars().count() > 15 {
            label.push('…')
        }
        text(dc, x + 64, y + 109, &label, 13, WHITE, false);
        RestoreDC(dc, state);
        text(dc, x + 138, y + 109, "\u{e70f}", 14, WHITE, true);
        text(dc, x + 169, y + 109, "\u{e74d}", 14, 0xffabad, true);
    }
    if let Some(action) = lib.naming {
        pill(dc, 12, 317, 226, 34, 16, 0x493d34);
        text(dc, 274, 334, "Cancel", 14, WHITE, false);
        pill(dc, 312, 318, 92, 32, 30, BLUE);
        text(
            dc,
            358,
            334,
            match action {
                Naming::New => "Save",
                Naming::Rename(_) => "Rename",
            },
            14,
            WHITE,
            false,
        );
    } else if let Some(action) = lib.pending {
        let (msg, confirm) = match action {
            Pending::Delete(_) => ("Delete saved board?", "Delete"),
            Pending::Replace(_) => ("Discard unsaved edits?", "Load board"),
        };
        text(dc, 98, 334, msg, 14, WHITE, false);
        text(dc, 234, 334, "Cancel", 14, WHITE, false);
        pill(dc, 284, 318, 118, 32, 32, 0xbc4052);
        text(dc, 343, 334, confirm, 14, WHITE, false);
    } else {
        let count = format!("{} saved", lib.paths.len());
        text(
            dc,
            93,
            334,
            if lib.status.is_empty() {
                &count
            } else {
                lib.status
            },
            14,
            WHITE,
            false,
        );
        let pages = lib.paths.len().div_ceil(4).max(1);
        if pages > 1 {
            text(
                dc,
                283,
                334,
                "\u{e76b}",
                14,
                if lib.page > 0 { WHITE } else { 0x888888 },
                true,
            );
            text(
                dc,
                334,
                334,
                &format!("{} / {}", lib.page + 1, pages),
                14,
                WHITE,
                false,
            );
            text(
                dc,
                385,
                334,
                "\u{e76c}",
                14,
                if lib.page + 1 < pages {
                    WHITE
                } else {
                    0x888888
                },
                true,
            );
        }
    }
}
