use windows_sys::Win32::NetworkManagement::WNet as wnet;

pub use wnet::WNetAddConnectionW as WNetAddConnection;

pub use wnet::WNetCancelConnectionW as WNetCancelConnection;

pub use wnet::WNetGetConnectionW as WNetGetConnection;
