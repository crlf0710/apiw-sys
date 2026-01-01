use windows_sys::Win32::Media::Multimedia as mm;

pub use mm::CloseDriver;

pub use mm::GetDriverModuleHandle;

pub use mm::DefDriverProc;

removed_item!(
    pub use mm::GetNextDriver;
);

pub type DriverProc = opt_inner_type!(mm::DRIVERPROC);

pub use mm::OpenDriver;

removed_item!(
    pub use mm::GetDriverInfo;
);

pub use mm::SendDriverMessage;
