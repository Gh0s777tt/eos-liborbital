// Should be in sync with `orbclient::WindowFlag`
pub const ORB_WINDOW_ASYNC: u32 = 0x0001;
pub const ORB_WINDOW_BACK: u32 = 0x0002;
pub const ORB_WINDOW_FRONT: u32 = 0x0004;
pub const ORB_WINDOW_RESIZABLE: u32 = 0x0008;
pub const ORB_WINDOW_UNCLOSABLE: u32 = 0x0010;
pub const ORB_WINDOW_BORDERLESS: u32 = 0x0020;
pub const ORB_WINDOW_TRANSPARENT: u32 = 0x0040;
pub const ORB_WINDOW_MAXIMIZED: u32 = 0x0080;
pub const ORB_WINDOW_FULLSCREEN: u32 = 0x0100;
pub const ORB_WINDOW_HIDDEN: u32 = 0x0200;
pub const ORB_WINDOW_SCALABLE: u32 = 0x0400;

// Should be in sync with `orbclient::WindowDragKind`
pub const ORB_WINDOW_DRAG_NONE: u32 = 0;
pub const ORB_WINDOW_DRAG_MOVE: u32 = 1;
pub const ORB_WINDOW_DRAG_RESIZE_LEFT: u32 = 2;
pub const ORB_WINDOW_DRAG_RESIZE_RIGHT: u32 = 3;
pub const ORB_WINDOW_DRAG_RESIZE_BOTTOM: u32 = 4;
pub const ORB_WINDOW_DRAG_RESIZE_TOP: u32 = 5;

// Should be in sync with `orbclient::MediaKind`
pub const ORB_MEDIA_TEXT: u32 = 1;
pub const ORB_MEDIA_FILE: u32 = 2;
pub const ORB_MEDIA_URI: u32 = 3;
pub const ORB_MEDIA_DATA: u32 = 4;

// Should be in sync with `orbclient::ClipboardKind`
pub const ORB_CLIPBOARD_COPY: u32 = 1;
pub const ORB_CLIPBOARD_CUT: u32 = 2;
pub const ORB_CLIPBOARD_PASTE: u32 = 3;

// Should be in sync with `orbclient::DropKind`
pub const ORB_DROP_COPY: u32 = 1;
pub const ORB_DROP_MOVE: u32 = 2;
pub const ORB_DROP_LINK: u32 = 4;
pub const ORB_DROP_NONE: u32 = 0;

// copied from orbclient/src/event.rs, then replace ' CONTROLLER_' to ' ORB_CONTROLLER_'
pub const ORB_CONTROLLER_AXIS_X: u16 = 0x30;
pub const ORB_CONTROLLER_AXIS_Y: u16 = 0x31;
pub const ORB_CONTROLLER_AXIS_Z: u16 = 0x32;
pub const ORB_CONTROLLER_AXIS_RX: u16 = 0x33;
pub const ORB_CONTROLLER_AXIS_RY: u16 = 0x34;
pub const ORB_CONTROLLER_AXIS_RZ: u16 = 0x35;
pub const ORB_CONTROLLER_A: u16 = 1;
pub const ORB_CONTROLLER_B: u16 = 2;
pub const ORB_CONTROLLER_X: u16 = 3;
pub const ORB_CONTROLLER_Y: u16 = 4;
pub const ORB_CONTROLLER_LB: u16 = 5;
pub const ORB_CONTROLLER_RB: u16 = 6;
pub const ORB_CONTROLLER_BACK: u16 = 7;
pub const ORB_CONTROLLER_START: u16 = 8;
pub const ORB_CONTROLLER_LS: u16 = 9;
pub const ORB_CONTROLLER_RS: u16 = 10;
pub const ORB_CONTROLLER_GUIDE: u16 = 11;
pub const ORB_CONTROLLER_DPAD_UP: u16 = 0x90;
pub const ORB_CONTROLLER_DPAD_DOWN: u16 = 0x91;
pub const ORB_CONTROLLER_DPAD_RIGHT: u16 = 0x92;
pub const ORB_CONTROLLER_DPAD_LEFT: u16 = 0x93;

// copied from orbclient/src/event.rs, then replace ' K_' to ' ORB_KEY_'

// Mapped closely with scancodes from XT keyboard.
// Unconventional ranges should be in 0x60-0x7F, 0x80 and above are for media keys
// See https://aeb.win.tue.nl/linux/kbd/scancodes-10.html

pub const ORB_KEY_A: u8 = 0x1E;
pub const ORB_KEY_B: u8 = 0x30;
pub const ORB_KEY_C: u8 = 0x2E;
pub const ORB_KEY_D: u8 = 0x20;
pub const ORB_KEY_E: u8 = 0x12;
pub const ORB_KEY_F: u8 = 0x21;
pub const ORB_KEY_G: u8 = 0x22;
pub const ORB_KEY_H: u8 = 0x23;
pub const ORB_KEY_I: u8 = 0x17;
pub const ORB_KEY_J: u8 = 0x24;
pub const ORB_KEY_K: u8 = 0x25;
pub const ORB_KEY_L: u8 = 0x26;
pub const ORB_KEY_M: u8 = 0x32;
pub const ORB_KEY_N: u8 = 0x31;
pub const ORB_KEY_O: u8 = 0x18;
pub const ORB_KEY_P: u8 = 0x19;
pub const ORB_KEY_Q: u8 = 0x10;
pub const ORB_KEY_R: u8 = 0x13;
pub const ORB_KEY_S: u8 = 0x1F;
pub const ORB_KEY_T: u8 = 0x14;
pub const ORB_KEY_U: u8 = 0x16;
pub const ORB_KEY_V: u8 = 0x2F;
pub const ORB_KEY_W: u8 = 0x11;
pub const ORB_KEY_X: u8 = 0x2D;
pub const ORB_KEY_Y: u8 = 0x15;
pub const ORB_KEY_Z: u8 = 0x2C;
pub const ORB_KEY_0: u8 = 0x0B;
pub const ORB_KEY_1: u8 = 0x02;
pub const ORB_KEY_2: u8 = 0x03;
pub const ORB_KEY_3: u8 = 0x04;
pub const ORB_KEY_4: u8 = 0x05;
pub const ORB_KEY_5: u8 = 0x06;
pub const ORB_KEY_6: u8 = 0x07;
pub const ORB_KEY_7: u8 = 0x08;
pub const ORB_KEY_8: u8 = 0x09;
pub const ORB_KEY_9: u8 = 0x0A;

// Numpad keys (codes 0x70-0x7f)

pub const ORB_KEY_NUM_0: u8 = 0x70;
pub const ORB_KEY_NUM_1: u8 = 0x71;
pub const ORB_KEY_NUM_2: u8 = 0x72;
pub const ORB_KEY_NUM_3: u8 = 0x73;
pub const ORB_KEY_NUM_4: u8 = 0x74;
pub const ORB_KEY_NUM_5: u8 = 0x75;
pub const ORB_KEY_NUM_6: u8 = 0x76;
pub const ORB_KEY_NUM_7: u8 = 0x77;
pub const ORB_KEY_NUM_8: u8 = 0x78;
pub const ORB_KEY_NUM_9: u8 = 0x79;
pub const ORB_KEY_NUM_PERIOD: u8 = 0x7a;
pub const ORB_KEY_NUM_PLUS: u8 = 0x7c;
pub const ORB_KEY_NUM_MINUS: u8 = 0x7b;
pub const ORB_KEY_NUM_ASTERISK: u8 = 0x7d;
pub const ORB_KEY_NUM_SLASH: u8 = 0x7e;
pub const ORB_KEY_NUM_ENTER: u8 = 0x7f;

/// Tick/tilde key
pub const ORB_KEY_TICK: u8 = 0x29;
/// Minus/underline key
pub const ORB_KEY_MINUS: u8 = 0x0C;
/// Equals/plus key
pub const ORB_KEY_EQUALS: u8 = 0x0D;
/// Backslash/pipe key
pub const ORB_KEY_BACKSLASH: u8 = 0x2B;
/// Bracket open key
pub const ORB_KEY_BRACE_OPEN: u8 = 0x1A;
/// Bracket close key
pub const ORB_KEY_BRACE_CLOSE: u8 = 0x1B;
/// Semicolon key
pub const ORB_KEY_SEMICOLON: u8 = 0x27;
/// Quote key
pub const ORB_KEY_QUOTE: u8 = 0x28;
/// Comma key
pub const ORB_KEY_COMMA: u8 = 0x33;
/// Period key
pub const ORB_KEY_PERIOD: u8 = 0x34;
/// Slash key
pub const ORB_KEY_SLASH: u8 = 0x35;
/// Backspace key
pub const ORB_KEY_BKSP: u8 = 0x0E;
/// Space key
pub const ORB_KEY_SPACE: u8 = 0x39;
/// Tab key
pub const ORB_KEY_TAB: u8 = 0x0F;
/// Capslock
pub const ORB_KEY_CAPS: u8 = 0x3A;
/// Left shift
pub const ORB_KEY_LEFT_SHIFT: u8 = 0x2A;
/// Right shift
pub const ORB_KEY_RIGHT_SHIFT: u8 = 0x36;
/// Control key (deprecated)
pub const ORB_KEY_CTRL: u8 = 0x1D;
/// Left control key
pub const ORB_KEY_LEFT_CTRL: u8 = 0x1D;
/// Right control key
pub const ORB_KEY_RIGHT_CTRL: u8 = 0x64;
/// Alt key
pub const ORB_KEY_ALT: u8 = 0x38;
/// AltGr key
pub const ORB_KEY_ALT_GR: u8 = 0x64;
/// Enter key
pub const ORB_KEY_ENTER: u8 = 0x1C;
/// Escape key
pub const ORB_KEY_ESC: u8 = 0x01;
/// Print screen key
pub const ORB_KEY_PRTSC: u8 = 0x37;
/// F1 key
pub const ORB_KEY_F1: u8 = 0x3B;
/// F2 key
pub const ORB_KEY_F2: u8 = 0x3C;
/// F3 key
pub const ORB_KEY_F3: u8 = 0x3D;
/// F4 key
pub const ORB_KEY_F4: u8 = 0x3E;
/// F5 key
pub const ORB_KEY_F5: u8 = 0x3F;
/// F6 key
pub const ORB_KEY_F6: u8 = 0x40;
/// F7 key
pub const ORB_KEY_F7: u8 = 0x41;
/// F8 key
pub const ORB_KEY_F8: u8 = 0x42;
/// F9 key
pub const ORB_KEY_F9: u8 = 0x43;
/// F10 key
pub const ORB_KEY_F10: u8 = 0x44;
/// Num lock key
pub const ORB_KEY_NUM: u8 = 0x45;
/// Scroll lock key
pub const ORB_KEY_SCROLL: u8 = 0x46;
/// Home key
pub const ORB_KEY_HOME: u8 = 0x47;
/// Up key
pub const ORB_KEY_UP: u8 = 0x48;
/// Page up key
pub const ORB_KEY_PGUP: u8 = 0x49;
/// Left key
pub const ORB_KEY_LEFT: u8 = 0x4B;
/// Right key
pub const ORB_KEY_RIGHT: u8 = 0x4D;
/// End key
pub const ORB_KEY_END: u8 = 0x4F;
/// Down key
pub const ORB_KEY_DOWN: u8 = 0x50;
/// Page down key
pub const ORB_KEY_PGDN: u8 = 0x51;
/// Insert key (deprecated)
pub const ORB_KEY_INS: u8 = 0x52;
/// Insert key
pub const ORB_KEY_INSERT: u8 = 0x52;
/// Delete key
pub const ORB_KEY_DEL: u8 = 0x53;
/// F11 key
pub const ORB_KEY_F11: u8 = 0x57;
/// F12 key
pub const ORB_KEY_F12: u8 = 0x58;
/// SUPER/META/WIN Key (deprecated)
pub const ORB_KEY_SUPER: u8 = 0x5B;
/// SUPER/META/WIN Left Key
pub const ORB_KEY_LEFT_SUPER: u8 = 0x5B;
/// SUPER/META/WIN Right Key
pub const ORB_KEY_RIGHT_SUPER: u8 = 0x5C;
/// Application key
pub const ORB_KEY_APP: u8 = 0x5D;
/// Power off key
pub const ORB_KEY_POWER: u8 = 0x5E;
/// Sleep key
pub const ORB_KEY_SLEEP: u8 = 0x5F;

// Media keys are derived from MF II keyboards
// See https://www.scs.stanford.edu/10wi-cs140/pintos/specs/kbd/scancodes-5.html

/// Media Key for Volume toggle (mute/unmute)
pub const ORB_KEY_VOLUME_TOGGLE: u8 = 0x80 + 0x20;
/// Media Key for Volume Down
pub const ORB_KEY_VOLUME_DOWN: u8 = 0x80 + 0x2E;
/// Media Key for Volume Up
pub const ORB_KEY_VOLUME_UP: u8 = 0x80 + 0x30;
/// Media Key for Play/pause
pub const ORB_KEY_MEDIA_PLAY_PAUSE: u8 = 0x80 + 0x22;
/// Media Key for Stop
pub const ORB_KEY_MEDIA_STOP: u8 = 0x80 + 0x24;
/// Media Key for Fast forward/next track
pub const ORB_KEY_MEDIA_FAST_FORWARD: u8 = 0x80 + 0x19;
/// Media Key for Rewind/previous track
pub const ORB_KEY_MEDIA_REWIND: u8 = 0x80 + 0x10;
