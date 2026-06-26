extern crate orbclient;

use std::ffi::{CStr, CString};
use std::mem::transmute;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::raw::{c_char, c_int};

use orbclient::event::*;
use orbclient::{
    get_display_size, EventIter, MediaKind, Renderer, Surface, Window, WindowDragKind, WindowFlag,
};

mod constants;
pub use constants::*;

// Should be in sync with `orbclient::event::EventOption`
#[repr(C)]
pub enum OrbEventOption {
    Key {
        character: u32,
        scancode: u8,
        pressed: bool,
    },
    TextInput {
        character: u32,
    },
    Mouse {
        x: i32,
        y: i32,
    },
    MouseRelative {
        dx: i32,
        dy: i32,
    },
    Button {
        left: bool,
        middle: bool,
        right: bool,
    },
    Scroll {
        x: i32,
        y: i32,
    },
    Quit {},
    Focus {
        focused: bool,
    },
    Move {
        x: i32,
        y: i32,
    },
    Resize {
        width: u32,
        height: u32,
    },
    Screen {
        width: u32,
        height: u32,
    },
    Clipboard {
        kind: u8,
        size: usize,
    },
    ClipboardUpdate,
    Drop {
        kind: u8,
        size: usize,
        x: i32,
        y: i32,
    },
    Hover {
        entered: bool,
    },
    Scale {
        scale: i32,
        baseline: i32,
    },
    DragEnter {
        kind: u8,
        size: usize,
    },
    DragMove {
        kind: u8,
        size: usize,
        x: i32,
        y: i32,
    },
    DragLeave,
    ControllerAxis {
        id: u32,
        axis: u16,
        value: i32,
    },
    ControllerButton {
        id: u32,
        button: u16,
        pressed: bool,
    },
    Unknown {
        code: i64,
        a: i64,
        b: i64,
    },
    None,
}

impl From<EventOption> for OrbEventOption {
    fn from(event: EventOption) -> Self {
        match event {
            EventOption::Key(KeyEvent {
                character,
                scancode,
                pressed,
            }) => OrbEventOption::Key {
                character: character as u32,
                scancode,
                pressed,
            },
            EventOption::TextInput(TextInputEvent { character }) => OrbEventOption::TextInput {
                character: character as u32,
            },
            EventOption::Mouse(MouseEvent { x, y }) => OrbEventOption::Mouse { x, y },
            EventOption::MouseRelative(MouseRelativeEvent { dx, dy }) => {
                OrbEventOption::MouseRelative { dx, dy }
            }
            EventOption::Button(ButtonEvent {
                left,
                middle,
                right,
            }) => OrbEventOption::Button {
                left,
                middle,
                right,
            },
            EventOption::Scroll(ScrollEvent { x, y }) => OrbEventOption::Scroll { x, y },
            EventOption::Quit(QuitEvent {}) => OrbEventOption::Quit {},
            EventOption::Focus(FocusEvent { focused }) => OrbEventOption::Focus { focused },
            EventOption::Move(MoveEvent { x, y }) => OrbEventOption::Move { x, y },
            EventOption::Resize(ResizeEvent { width, height }) => {
                OrbEventOption::Resize { width, height }
            }
            EventOption::Screen(ScreenEvent { width, height }) => {
                OrbEventOption::Screen { width, height }
            }
            EventOption::Clipboard(ClipboardEvent { kind, size }) => OrbEventOption::Clipboard {
                kind: kind.to_u8(),
                size,
            },
            EventOption::ClipboardUpdate(ClipboardUpdateEvent) => OrbEventOption::ClipboardUpdate,
            EventOption::Drop(DropEvent { kind, size, x, y }) => OrbEventOption::Drop {
                kind: kind.to_u8(),
                size,
                x,
                y,
            },
            EventOption::Hover(HoverEvent { entered }) => OrbEventOption::Hover { entered },
            EventOption::Scale(ScaleEvent { scale, baseline }) => {
                OrbEventOption::Scale { scale, baseline }
            }
            EventOption::DragEnter(DragEnterEvent { kind, size }) => OrbEventOption::DragEnter {
                kind: kind.to_u8(),
                size,
            },
            EventOption::DragMove(DragMoveEvent { kind, size, x, y }) => OrbEventOption::DragMove {
                kind: kind.to_u8(),
                size,
                x,
                y,
            },
            EventOption::DragLeave(DragLeaveEvent {}) => OrbEventOption::DragLeave,
            EventOption::ControllerAxis(ControllerAxisEvent { id, axis, value }) => {
                OrbEventOption::ControllerAxis { id, axis, value }
            }
            EventOption::ControllerButton(ControllerButtonEvent {
                id,
                button,
                pressed,
            }) => OrbEventOption::ControllerButton {
                id,
                button,
                pressed,
            },
            EventOption::Unknown(Event { code, a, b }) => OrbEventOption::Unknown { code, a, b },
            EventOption::None => OrbEventOption::None,
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn orb_display_width() -> u32 {
    get_display_size().unwrap().0
}

#[no_mangle]
pub unsafe extern "C" fn orb_display_height() -> u32 {
    get_display_size().unwrap().1
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_new(
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    title: *const c_char,
) -> *mut Window {
    orb_window_new_flags(x, y, w, h, title, 0)
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_new_flags(
    x: i32,
    y: i32,
    w: u32,
    h: u32,
    title: *const c_char,
    flags: u32,
) -> *mut Window {
    let flags_vec = {
        let mut res = Vec::new();
        if flags & ORB_WINDOW_ASYNC != 0 {
            res.push(WindowFlag::Async);
        }
        if flags & ORB_WINDOW_BACK != 0 {
            res.push(WindowFlag::Back);
        }
        if flags & ORB_WINDOW_FRONT != 0 {
            res.push(WindowFlag::Front);
        }
        if flags & ORB_WINDOW_RESIZABLE != 0 {
            res.push(WindowFlag::Resizable);
        }
        if flags & ORB_WINDOW_UNCLOSABLE != 0 {
            res.push(WindowFlag::Unclosable);
        }
        if flags & ORB_WINDOW_BORDERLESS != 0 {
            res.push(WindowFlag::Borderless);
        }
        if flags & ORB_WINDOW_TRANSPARENT != 0 {
            res.push(WindowFlag::Transparent);
        }
        if flags & ORB_WINDOW_MAXIMIZED != 0 {
            res.push(WindowFlag::Maximized);
        }
        if flags & ORB_WINDOW_FULLSCREEN != 0 {
            res.push(WindowFlag::Fullscreen);
        }
        if flags & ORB_WINDOW_HIDDEN != 0 {
            res.push(WindowFlag::Hidden);
        }
        if flags & ORB_WINDOW_SCALABLE != 0 {
            res.push(WindowFlag::Scalable);
        }
        res
    };

    let title = CStr::from_ptr(title).to_string_lossy();
    transmute(Box::new(
        Window::new_flags(x, y, w, h, &title, &flags_vec).unwrap(),
    ))
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_from_fd(fd: c_int) -> *mut Window {
    transmute(Box::new(Window::from_raw_fd(fd)))
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_destroy(window: &mut Window) {
    let window: Box<Window> = transmute(window);
    drop(window);
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_data(window: &mut Window) -> *mut u32 {
    window.data_mut().as_mut_ptr() as *mut u32
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_fd(window: &mut Window) -> c_int {
    window.as_raw_fd()
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_width(window: &mut Window) -> u32 {
    window.width()
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_height(window: &mut Window) -> u32 {
    window.height()
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_x(window: &mut Window) -> i32 {
    window.x()
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_y(window: &mut Window) -> i32 {
    window.y()
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_set_mouse_cursor(window: &mut Window, cursor: bool) {
    window.set_mouse_cursor(cursor);
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_set_mouse_grab(window: &mut Window, grab: bool) {
    window.set_mouse_grab(grab);
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_set_mouse_relative(window: &mut Window, relative: bool) {
    window.set_mouse_relative(relative);
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_set_window_drag(window: &mut Window, window_drag_kind: i64) {
    let Some(kind) = WindowDragKind::from_u8(window_drag_kind) else {
        return;
    };
    window.set_window_drag(kind);
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_get_clipboard(
    window: &mut Window,
    media_kind: &mut i64,
) -> *mut c_char {
    match window.clipboard_c() {
        Some((kind, text)) => {
            *media_kind = kind.to_i64();
            text.into_raw()
        }
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_set_clipboard(
    window: &mut Window,
    content: *const c_char,
    media_kind: i64,
) -> bool {
    let Ok(content) = CStr::from_ptr(content).to_str() else {
        return false;
    };
    window.set_clipboard(content, MediaKind::from_i64(media_kind))
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_peek_drop_content(
    window: &mut Window,
    media_kind: &mut i64,
) -> *const c_char {
    match window.peek_drop_content_c() {
        Some((kind, text)) => {
            *media_kind = kind.to_i64();
            text.into_raw()
        }
        None => std::ptr::null_mut(),
    }
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_pop_drop_content(window: &mut Window) -> bool {
    window.pop_drop_content()
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_set_drop_accept(window: &mut Window, accept: bool) -> bool {
    window.set_drop_accept(accept)
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_push_drag_content(
    window: &mut Window,
    content: *const c_char,
    kind: i64,
) -> bool {
    let Ok(content) = CStr::from_ptr(content).to_str() else {
        return false;
    };
    window.push_drag_content(&content, MediaKind::from_i64(kind))
}

/// To be used after orb_window_get_clipboard or orb_window_peek_drop_content
#[no_mangle]
pub unsafe extern "C" fn orb_string_free(ptr: *mut c_char) {
    if !ptr.is_null() {
        drop(CString::from_raw(ptr));
    }
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_set_pos(window: &mut Window, x: i32, y: i32) {
    window.set_pos(x, y);
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_set_size(window: &mut Window, w: u32, h: u32) {
    window.set_size(w, h);
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_set_title(window: &mut Window, title: *const c_char) {
    let title = CStr::from_ptr(title).to_string_lossy();
    window.set_title(&title);
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_sync(window: &mut Window) {
    window.sync();
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_update(window: &mut Window) {
    window.update();
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_update_rects(
    window: &mut Window,
    rects: *const i32,
    rects_len: u32,
) {
    let mut damages = Vec::with_capacity(rects_len as usize);
    for i in 0..(rects_len as usize) {
        damages.push((
            *rects.add(i * 4),
            *rects.add(i * 4 + 1),
            (*rects.add(i * 4 + 2)) as u32,
            (*rects.add(i * 4 + 3)) as u32,
        ));
    }
    window.update_rects(&damages[..]);
}

#[no_mangle]
pub unsafe extern "C" fn orb_window_events(window: &mut Window) -> *mut EventIter {
    transmute(Box::new(window.events()))
}

#[no_mangle]
pub unsafe extern "C" fn orb_events_next(event_iter: &mut EventIter) -> OrbEventOption {
    if let Some(event) = event_iter.next() {
        OrbEventOption::from(event.to_option())
    } else {
        OrbEventOption::None
    }
}

#[no_mangle]
pub unsafe extern "C" fn orb_events_destroy(event_iter: &mut EventIter) {
    let event_iter: Box<EventIter> = transmute(event_iter);
    drop(event_iter);
}

#[no_mangle]
pub unsafe extern "C" fn orb_surface_new(w: u32, h: u32, _flags: u32) -> *mut Surface {
    transmute(Box::new(Surface::new_flags(w, h, &[]).unwrap()))
}

#[no_mangle]
pub unsafe extern "C" fn orb_surface_width(surface: &mut Surface) -> u32 {
    surface.width()
}

#[no_mangle]
pub unsafe extern "C" fn orb_surface_height(surface: &mut Surface) -> u32 {
    surface.height()
}

#[no_mangle]
pub unsafe extern "C" fn orb_surface_set_size(surface: &mut Surface, w: u32, h: u32) {
    surface.set_size(w, h);
}

#[no_mangle]
#[cfg(target_os = "redox")]
pub unsafe extern "C" fn orb_surface_fd(surface: &mut Surface) -> c_int {
    surface.as_raw_fd()
}

#[no_mangle]
#[cfg(target_os = "redox")]
pub unsafe extern "C" fn orb_surface_from_fd(fd: c_int) -> *mut Surface {
    transmute(Box::new(Surface::from_raw_fd(fd)))
}

#[no_mangle]
pub unsafe extern "C" fn orb_surface_data(surface: &mut Surface) -> *mut u32 {
    surface.data_mut().as_mut_ptr() as *mut u32
}

#[no_mangle]
pub unsafe extern "C" fn orb_surface_destroy(surface: &mut Surface) {
    let surface: Box<Surface> = transmute(surface);
    drop(surface);
}
