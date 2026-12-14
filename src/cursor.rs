use super::*;

// A native cursor follows the pointer even when the canvas isn't repainting.
// Keep just the current shape and replace it when the tool, size or ink changes.
#[derive(Default)]
pub(super) struct Tip {
    handle: HCURSOR,
    key: (i32, Option<u32>),
}
impl Tip {
    pub(super) unsafe fn show(&mut self, width: i32, color: Option<u32>) {
        if self.key != (width, color) || self.handle.is_null() {
            let next = make_cursor(width, color);
            if next.is_null() {
                SetCursor(LoadCursorW(null_mut(), IDC_CROSS));
                return;
            }
            SetCursor(next);
            if !self.handle.is_null() {
                DestroyCursor(self.handle);
            }
            self.handle = next;
            self.key = (width, color);
        } else {
            SetCursor(self.handle);
        }
    }
}
impl Drop for Tip {
    fn drop(&mut self) {
        unsafe {
            if !self.handle.is_null() {
                if GetCursor() == self.handle {
                    SetCursor(LoadCursorW(null_mut(), IDC_ARROW));
                }
                DestroyCursor(self.handle);
            }
        }
    }
}

unsafe fn make_cursor(width: i32, color: Option<u32>) -> HCURSOR {
    let radius = width as f32 * 0.5;
    let center = (width + 1) / 2 + 4;
    let side = 2 * center;
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as _,
            biWidth: side,
            biHeight: -side,
            biPlanes: 1,
            biBitCount: 32,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut data = null_mut();
    let dc = GetDC(null_mut());
    let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut data, null_mut(), 0);
    ReleaseDC(null_mut(), dc);
    if bitmap.is_null() {
        return null_mut();
    }
    let pixels = std::slice::from_raw_parts_mut(data.cast::<u32>(), (side * side) as usize);
    for y in 0..side {
        for x in 0..side {
            let distance = ((x - center) as f32).hypot((y - center) as f32);
            // Match the stroke rasterizer's half-pixel falloff. Keep both
            // contrast bands outside the tool footprint, including at 1 px.
            let delta = radius + 0.5 - distance;
            let inner = delta.clamp(0., 1.);
            let white = (delta + 1.).clamp(0., 1.) - inner;
            let black = (delta + 2.).clamp(0., 1.) - inner - white;
            let ink = if color.is_some() {
                inner * (1. - 0.84 * (delta - 0.5).clamp(0., 1.))
            } else {
                0.
            };
            let alpha = (white + black + ink).clamp(0., 1.);
            let mut pixel = ((255. * alpha).round() as u32) << 24;
            for shift in [0, 8, 16] {
                let channel = ((color.unwrap_or_default() >> shift) & 255) as f32;
                pixel |= ((255. * white + ink * channel).round() as u32) << shift;
            }
            pixels[(y * side + x) as usize] = pixel;
        }
    }
    let mask = CreateBitmap(side, side, 1, 1, null());
    if mask.is_null() {
        DeleteObject(bitmap);
        return null_mut();
    }
    let cursor = CreateIconIndirect(&ICONINFO {
        fIcon: 0,
        xHotspot: center as _,
        yHotspot: center as _,
        hbmMask: mask,
        hbmColor: bitmap,
    });
    DeleteObject(mask);
    DeleteObject(bitmap);
    cursor
}
