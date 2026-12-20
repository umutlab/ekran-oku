use anyhow::{Result, ensure};
use eframe::egui::{ColorImage, Rect};
use std::ptr::null_mut;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub fn cursor() -> POINT {
    let mut p = POINT::default();
    unsafe {
        GetCursorPos(&mut p);
    }
    p
}

fn monitor(p: POINT) -> MONITORINFO {
    let mut m = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        GetMonitorInfoW(MonitorFromPoint(p, MONITOR_DEFAULTTONEAREST), &mut m);
    }
    m
}

pub fn show(hwnd: isize, rect: RECT, top: bool) {
    unsafe {
        let window = hwnd as HWND;
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        SetWindowPos(
            window,
            if top { HWND_TOPMOST } else { HWND_NOTOPMOST },
            rect.left,
            rect.top,
            rect.right - rect.left,
            rect.bottom - rect.top,
            SWP_SHOWWINDOW,
        );
        SetForegroundWindow(window);
    }
}

pub fn popup(hwnd: isize, p: POINT, scale: f32) {
    let work = monitor(p).rcWork;
    let w = ((442. * scale) as i32).min(work.right - work.left);
    let h = ((504. * scale) as i32).min(work.bottom - work.top);
    let x = if p.x + w + 14 <= work.right {
        p.x + 14
    } else {
        (p.x - w - 14).max(work.left)
    };
    let y = (p.y + 10).clamp(work.top, work.bottom - h);
    show(
        hwnd,
        RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        },
        false,
    );
}

pub struct Shot {
    pub area: RECT,
    pub bytes: Vec<u8>,
    pub w: usize,
    pub h: usize,
}
impl Shot {
    pub fn capture(hwnd: isize) -> Result<Self> {
        let area = monitor(cursor()).rcMonitor;
        let (w, h) = (area.right - area.left, area.bottom - area.top);
        ensure!(
            w > 0 && h > 0 && i64::from(w) * i64::from(h) <= 36_000_000,
            "Ekran boyutu desteklenmiyor."
        );
        let mut bytes = vec![0; w as usize * h as usize * 4];
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: w,
                biHeight: -h,
                biPlanes: 1,
                biBitCount: 32,
                ..Default::default()
            },
            ..Default::default()
        };
        // Release every GDI handle before propagating a capture failure.
        unsafe {
            let win = hwnd as HWND;
            if IsIconic(win) == 0 {
                ShowWindow(win, SW_HIDE);
                std::thread::sleep(std::time::Duration::from_millis(45));
            }
            let desktop = GetDC(null_mut());
            let mem = CreateCompatibleDC(desktop);
            let bitmap = CreateCompatibleBitmap(desktop, w, h);
            let old = SelectObject(mem, bitmap);
            let ok = BitBlt(
                mem,
                0,
                0,
                w,
                h,
                desktop,
                area.left,
                area.top,
                SRCCOPY | CAPTUREBLT,
            );
            SelectObject(mem, old);
            let rows = GetDIBits(
                mem,
                bitmap,
                0,
                h as u32,
                bytes.as_mut_ptr().cast(),
                &mut info,
                DIB_RGB_COLORS,
            );
            DeleteObject(bitmap);
            DeleteDC(mem);
            ReleaseDC(null_mut(), desktop);
            ensure!(ok != 0 && rows == h, "Ekran görüntüsü alınamadı.");
        }
        Ok(Self {
            area,
            bytes,
            w: w as usize,
            h: h as usize,
        })
    }
    pub fn image(&self) -> ColorImage {
        let mut img = ColorImage::filled([self.w, self.h], eframe::egui::Color32::BLACK);
        for (p, b) in img
            .pixels_mut()
            .iter_mut()
            .zip(self.bytes.as_chunks::<4>().0)
        {
            *p = eframe::egui::Color32::from_rgb(b[2], b[1], b[0]);
        }
        img
    }
    pub fn crop(&self, r: Rect, view: Rect) -> Result<(Vec<u8>, i32, i32)> {
        let x = |v: f32| {
            (((v - view.left()) / view.width() * self.w as f32).round() as usize).min(self.w)
        };
        let y = |v: f32| {
            (((v - view.top()) / view.height() * self.h as f32).round() as usize).min(self.h)
        };
        let (left, right, top, bottom) = (x(r.left()), x(r.right()), y(r.top()), y(r.bottom()));
        ensure!(
            right >= left + 4 && bottom >= top + 4,
            "Daha büyük bir alan seçin."
        );
        let mut pixels = Vec::with_capacity((right - left) * (bottom - top) * 4);
        for row in top..bottom {
            pixels.extend_from_slice(
                &self.bytes[(row * self.w + left) * 4..(row * self.w + right) * 4],
            );
        }
        for p in pixels.as_chunks_mut::<4>().0 {
            p[3] = 255;
        }
        Ok((pixels, (right - left) as i32, (bottom - top) as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;
    #[test]
    fn scaled_reverse_drag() {
        let mut s = Shot {
            area: RECT::default(),
            bytes: vec![0; 400],
            w: 10,
            h: 10,
        };
        s.bytes[88] = 42;
        let view = Rect::from_two_pos(pos2(0., 0.), pos2(5., 5.));
        let (buf, w, h) = s
            .crop(Rect::from_two_pos(pos2(12., 4.), pos2(1., 1.)), view)
            .unwrap();
        assert_eq!((w, h, buf.len(), buf[0]), (8, 6, 192, 42));
        assert!(s.crop(Rect::ZERO, view).is_err());
    }
}
