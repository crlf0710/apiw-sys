use windows_sys::Win32::Storage::FileSystem as storefs;

pub use storefs::CopyLZFile;

pub use storefs::LZClose;

pub use storefs::LZDone;

pub use storefs::LZInit;

pub use storefs::LZOpenFileW as LZOpenFile;

pub use storefs::LZRead;

pub use storefs::LZSeek;

pub use storefs::LZStart;
