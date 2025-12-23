#[macro_use]
mod macros;

/// Section 2 - Windows Subsystem (6-167)
#[cfg(feature = "windows-subsystem")]
pub mod windows_subsystem;

/// Section 3 - Graphics Subsystem (168-304)
#[cfg(feature = "graphics-subsystem")]
pub mod graphics_subsystem;

/// Section 4 - System Services (305-402)
#[cfg(feature = "system-services")]
pub mod system_services;

/// Section 5 - Application Support Functions (403-444)
#[cfg(feature = "application-support-functions")]
pub mod application_support_functions;

#[doc(hidden)]
pub mod deps {
    pub use windows_sys;
}

#[doc(hidden)]
mod helper {
    #[allow(dead_code)]
    pub trait OptInner {
        type Inner;
    }

    impl<T> OptInner for Option<T> {
        type Inner = T;
    }
}
