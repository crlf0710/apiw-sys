use windows_sys::Win32::UI::WindowsAndMessaging as winmsg;

pub type CBTProc = opt_inner_type!(winmsg::HOOKPROC);

pub type HardwareProc = opt_inner_type!(winmsg::HOOKPROC);

pub type JournalPlaybackProc = opt_inner_type!(winmsg::HOOKPROC);

pub type JournalRecordProc = opt_inner_type!(winmsg::HOOKPROC);

pub type KeyboardProc = opt_inner_type!(winmsg::HOOKPROC);

pub type MouseProc = opt_inner_type!(winmsg::HOOKPROC);

pub type ShellProc = opt_inner_type!(winmsg::HOOKPROC);
