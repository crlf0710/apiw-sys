use windows_sys::Win32::UI::Controls as ctrls;

pub type WordBreakProc = opt_inner_type!(ctrls::EDITWORDBREAKPROCW);
