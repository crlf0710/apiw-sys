use windows_sys::Win32::System::DataExchange as sysdx;

pub use sysdx::DdeAbandonTransaction;

pub use sysdx::DdeAccessData;

pub use sysdx::DdeAddData;

pub type DdeCallback = opt_inner_type!(sysdx::PFNCALLBACK);

pub use sysdx::DdeClientTransaction;

pub use sysdx::DdeCmpStringHandles;

pub use sysdx::DdeConnect;

pub use sysdx::DdeConnectList;

pub use sysdx::DdeCreateDataHandle;

pub use sysdx::DdeCreateStringHandleW as DdeCreateStringHandle;

pub use sysdx::DdeDisconnect;

pub use sysdx::DdeDisconnectList;

pub use sysdx::DdeEnableCallback;

pub use sysdx::DdeFreeDataHandle;

pub use sysdx::DdeFreeStringHandle;

pub use sysdx::DdeGetData;

pub use sysdx::DdeGetLastError;

pub use sysdx::DdeInitializeW as DdeInitialize;

pub use sysdx::DdeKeepStringHandle;

pub use sysdx::DdeNameService;

pub use sysdx::DdePostAdvise;

pub use sysdx::DdeQueryConvInfo;

pub use sysdx::DdeQueryNextServer;

pub use sysdx::DdeQueryStringW as DdeQueryString;

pub use sysdx::DdeReconnect;

pub use sysdx::DdeSetUserHandle;

pub use sysdx::DdeUnaccessData;

pub use sysdx::DdeUninitialize;
