//! Windows input helpers: which window has focus, the cursor position, whether a mouse button is down, and the one
//! copy keystroke sent per hotkey press. Only reads input state (nothing is intercepted); no game memory is read.

#[cfg(windows)]
mod win {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP,
        VK_CONTROL, VK_LBUTTON, VK_MENU, VK_RBUTTON,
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

    /// Left or right mouse button held right now (anywhere on screen).
    pub fn mouse_down() -> bool {
        unsafe {
            (GetAsyncKeyState(VK_LBUTTON as i32) | GetAsyncKeyState(VK_RBUTTON as i32)) as u16
                & 0x8000
                != 0
        }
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

    /// Ctrl+Alt+C: PoE2's advanced item copy (adds mod tiers and affix names).
    pub fn send_copy() {
        const VK_C: u16 = 0x43;
        let seq = [
            key(VK_CONTROL, false),
            key(VK_MENU, false),
            key(VK_C, false),
            key(VK_C, true),
            key(VK_MENU, true),
            key(VK_CONTROL, true),
        ];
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
    pub fn send_copy() {}
    pub fn mouse_down() -> bool {
        false
    }
}

pub use win::{cursor, foreground, mouse_down, send_copy};

pub fn game_focused(title: &str) -> bool {
    title == "Path of Exile 2" || title.starts_with("Path of Exile 2 ")
}
