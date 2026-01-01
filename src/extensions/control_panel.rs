use windows_sys::Win32::UI::Shell as shell;

pub type CplApplet = opt_inner_type!(shell::APPLET_PROC);
