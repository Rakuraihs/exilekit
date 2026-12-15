//! Windows input helpers: which window has focus, the cursor position, and the one copy keystroke
//! sent per hotkey press. No game memory is read.

#[cfg(windows)]
mod win {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, VK_CONTROL, VK_MENU,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetCursorPos, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId,
    };

    pub fn foreground() -> (String, bool) {
        unsafe {
            let h = GetForegroundWindow();
            if h.is_null() {
                return (String::new(), false);
            }
            let mut buf = [0u16; 256];
            let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, &mut pid);
            (
                String::from_utf16_lossy(&buf[..n.max(0) as usize]),
                pid == GetCurrentProcessId(),
            )
        }
    }

    pub fn cursor() -> (i32, i32) {
        let mut p = POINT { x: 0, y: 0 };
        unsafe { GetCursorPos(&mut p) };
        (p.x, p.y)
    }

    fn key(vk: u16, up: bool) -> INPUT {
        INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
                    wScan: 0,
                    dwFlags: if up { KEYEVENTF_KEYUP } else { 0 },
                    time: 0,
                    dwExtraInfo: 0,
                },
            },
        }
    }

    /// Ctrl+C, or with `advanced` Ctrl+Alt+C: PoE2's advanced item copy (adds roll ranges, mod tiers and affix
    /// names). The game also pins the hovered item's tooltip open when it sees Alt, so that is opt-in.
    pub fn send_copy(advanced: bool) {
        const VK_C: u16 = 0x43;
        let mut seq = vec![key(VK_CONTROL, false)];
        if advanced {
            seq.push(key(VK_MENU, false));
        }
        seq.extend([key(VK_C, false), key(VK_C, true)]);
        if advanced {
            seq.push(key(VK_MENU, true));
        }
        seq.push(key(VK_CONTROL, true));
        unsafe {
            SendInput(
                seq.len() as u32,
                seq.as_ptr(),
                std::mem::size_of::<INPUT>() as i32,
            )
        };
    }
}

#[cfg(not(windows))]
mod win {
    pub fn foreground() -> (String, bool) {
        (String::new(), false)
    }
    pub fn cursor() -> (i32, i32) {
        (0, 0)
    }
    pub fn send_copy(_advanced: bool) {}
}

pub use win::{cursor, foreground, send_copy};

pub fn game_focused(title: &str) -> bool {
    title == "Path of Exile 2" || title.starts_with("Path of Exile 2 ")
}
