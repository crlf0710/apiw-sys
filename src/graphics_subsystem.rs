#![allow(unused_doc_comments)]
use windows_sys::Win32::Graphics::Gdi::FONTENUMPROCW;
use windows_sys::Win32::Graphics::Gdi as gdi;
use windows_sys::Win32::UI::WindowsAndMessaging as winmsg;
use windows_sys::Win32::Storage::Xps as xps;
use windows_sys::Win32::Graphics::Printing as printing;

/// `#168` CreateCompatibleDC
///
/// creates a new memory device-context that is compatible with the devicecontext specified in the hdc parameter
pub use gdi::CreateCompatibleDC;

/// `#169` CreateDC
///
/// creates a device-context for the given device
pub use gdi::CreateDCW as CreateDC;

/// `#169` CreateIC
///
/// creates an information context for the device
pub use gdi::CreateICW as CreateIC;

/// `#170` GetDC
///
/// obtains a handle of the device-context (DC) for the client area of the given window
pub use gdi::GetDC;

/// `#170` GetWindowDC
///
/// retrieves the handle of the device-context for the given window, including both the client and non-client areas
pub use gdi::GetWindowDC;

/// `#170` GetDCEx
///
/// obtains the handle of the device-context of the given window
pub use gdi::GetDCEx;

/// `#171` DeleteDC
///
/// deletes the device-context specified in the `hdc` parameter
pub use gdi::DeleteDC;

/// `#172` ReleaseDC
///
/// releases the device-context specified in the `hdc` parameter
pub use gdi::ReleaseDC;

/// `#173` SaveDC
///
/// saves the current state of the device-context specified in the `hdc` parameter
pub use gdi::SaveDC;

/// `#173` RestoreDC
///
/// restores the state of the device-context specified by the `hdc` parameter using the information associated with the `nSavedDC` parameter
pub use gdi::RestoreDC;

/// `#174` ResetDC
///
/// updates the device-context based on information in the `DEVMODE` structure, specified by the `lpdm` parameter
pub use gdi::ResetDCW as ResetDC;

/// `#175` GetDCOrg
///
/// retrieves the coordinates of the final translation origin for the device-context, specified by `hdc` parameter
removed_item!(
    pub use gdi::GetDCOrg;
);

/// `#175a` GetDCOrgEx
///
/// retrieves the coordinates of the final translation origin for the device-context, specified by `hdc` parameter
pub use gdi::GetDCOrgEx;

/// `#176` CopyIcon
///
/// makes a copy of the icon
pub use winmsg::CopyIcon;

/// `#177` DrawIcon
///
/// draws the icon specified by the hndlicon parameter on the device specified by the `hdevc` parameter
pub use winmsg::DrawIcon;

/// `#178` DestroyIcon
///
/// destroys the icon resource that had been created using the `CreateIcon()` or the `LoadIcon()` functions
pub use winmsg::DestroyIcon;

/// `#179` CreateIcon
///
/// creates an icon using the specified parameters
pub use winmsg::CreateIcon;

/// `#180` UnrealizeObject
///
/// resets a brush or logical palette object
pub use gdi::UnrealizeObject;

/// `#181` PtVisible
///
/// determines if a point is in a device-context's clipping region
pub use gdi::PtVisible;

/// `#181` RectVisible
///
/// determines if any part of the rectangle is in a device-context's clipping region
pub use gdi::RectVisible;

/// `#182` SelectObject
///
/// selects an object into a device-context
pub use gdi::SelectObject;

/// `#183` DeleteObject
///
/// frees all memory associated with a pen, brush, font, bitmap, region, or palette object
pub use gdi::DeleteObject;

/// `#184` EnumObjects
///
/// enumerates all objects of a given type that are available in a device-context and passes the object information to a user-defined callback function.
pub use gdi::EnumObjects;

/// `#184` EnumObjectsProc
///
/// a user-defined, exported, enumeration callback function of type `GOBJENUMPROC` whose address is passed to the `EnumObjects()` function
pub type EnumObjectsProc = opt_inner_type!(gdi::GOBJENUMPROC);

/// `#185` GetObject
///
/// retrieves information about a given object and places the information into the given buffer
pub use gdi::GetObjectW as GetObject;

/// `#186` GetStockObject
///
/// returns a handle to a pen, brush, or font stock object
pub use gdi::GetStockObject;

/// `#187` IsGDIObject
///
/// determines if a given handle is not a handle to a graphics device interface (GDI) object
removed_item!(
    pub use gdi::IsGDIObject;
);

/// `#188` AnimatePalette
///
/// replaces the entries in a logical palette with new entries
pub use gdi::AnimatePalette;

/// `#189` CreatePalette
///
/// creates a logical palette
pub use gdi::CreatePalette;

/// `#190` GetNearestColor
///
/// finds a solid color that can be represented in the given device-context and that is closest to the specified color
pub use gdi::GetNearestColor;

/// `#190` GetNearestPaletteIndex
///
/// returns the index number of the logical palette entry whose color is closest to the specified color
pub use gdi::GetNearestPaletteIndex;

/// `#191` GetPaletteEntries
///
/// retrieves a logical palette's palette entry information and stores the information in an array of palette entry structures
pub use gdi::GetPaletteEntries;

/// `#191` GetSystemPaletteEntries
///
/// retrieves the system palette's palette entry information and stores the information in an array of palette entry structures
pub use gdi::GetSystemPaletteEntries;

/// `#191` SetPaletteEntries
///
/// replaces the entries in a logical palette with new entries
pub use gdi::SetPaletteEntries;

/// `#192` SetSystemPaletteUse
/// 
/// establishes the number of static colors in the system palette
pub use gdi::SetSystemPaletteUse;

/// `#192` GetSystemPaletteUse
/// 
/// gets the number of static colors in the system palette
pub use gdi::GetSystemPaletteUse;

/// `#193` RealizePalette
/// 
/// maps the palette entries of a device-context's palette to the system palette
pub use gdi::RealizePalette;

/// `#194` SelectPalette
/// 
/// assigns a logical palette to a device-context
pub use gdi::SelectPalette;

/// `#195` GetSysColor
/// 
/// retrieves the color of the specified display element
pub use gdi::GetSysColor;

/// `#196` SetSysColors
/// 
/// sets the colors of the specified display elements
pub use gdi::SetSysColors;

/// `#197` UpdateColors
/// 
/// updates the client area of the specified device-context matching the current colors in the client area to the system palette
pub use gdi::UpdateColors;

/// `#198` ResizePalette
/// 
/// changes the size of the logical palette identified by the `hndlpal` parameter
pub use gdi::ResizePalette;

/// `#199` CreateMetaFile
/// 
/// creates a metafile
pub use gdi::CreateMetaFileW as CreateMetaFile;

/// `#199` CloseMetaFile
/// 
/// close the metafile
pub use gdi::CloseMetaFile;

/// `#200` CopyMetaFile
/// 
/// copies a metafile and returns a handle to the new copy
pub use gdi::CopyMetaFileW as CopyMetaFile;

/// `#201` DeleteMetaFile
/// 
/// invalidates the metafile handle given in the `hMetaFile` parameter
pub use gdi::DeleteMetaFile;

/// `#202` EnumMetaFile
/// 
/// enumerates the metafile records of the metafile specified in the `hMetaFile` parameter
pub use gdi::EnumMetaFile;

/// `#202` EnumMetaFileProc
/// 
/// a user-defined, exported, enumeration callback function of type `MFENUMPROC` whose address is passed to the EnumMetaFile() function
pub type EnumMetaFileProc = opt_inner_type!(gdi::MFENUMPROC);

/// `#203` GetMetaFile
/// 
/// returns a metafile handle for a disk-based metafile
pub use gdi::GetMetaFileW as GetMetaFile;

/// `#204` SetMetaFileBits
/// 
/// creates a memory-based metafile using a given global block of memory
removed_item!(
    pub use gdi::SetMetaFileBits;
);

/// `#204` SetMetaFileBitsBetter
/// 
/// creates a memory-based metafile using a given global block of memory
removed_item!(
    pub use gdi::SetMetaFileBitsBetter;
);

/// `#204a` SetMetaFileBitsEx
/// 
/// creates a memory-based metafile using a given global block of memory
pub use gdi::SetMetaFileBitsEx;

/// `#205` PlayMetaFile
/// 
/// plays a metafile to a device-context
pub use gdi::PlayMetaFile;

/// `#205` PlayMetaFileRecord
/// 
/// plays a single metafile's record to a device-context
pub use gdi::PlayMetaFileRecord;

/// `#206` GetViewportExt
///
/// using the handle of the device-context found in the `hdc` parameter, retrieves the vertical and horizontal dimensions, in device units, of the device-context's viewport
removed_item!(
    pub use gdi::GetViewportExt;
);

/// `#206` GetViewportExtEx
///
/// using the handle of the device-context found in the `hdc` parameter, retrieves the vertical and horizontal dimensions, in device units, of the device-context's viewport
pub use gdi::GetViewportExtEx;

/// `#207` GetViewportOrg
/// 
/// retrieve the horizontal and vertical coordinates of the origin of the viewport associated with the device-context specified in the `hdc` parameter
removed_item!(
    pub use gdi::GetViewportOrg;
);

/// `#207` GetViewportOrgEx
/// 
/// retrieve the horizontal and vertical coordinates of the origin of the viewport associated with the device-context specified in the `hdc` parameter
pub use gdi::GetViewportOrgEx;

/// `#208` OffsetViewportOrg
/// 
/// offset the origin of the viewport associated with the device-context specified in the `hdc` parameter
removed_item!(
    pub use gdi::OffsetViewportOrg;
);

/// `#208` OffsetViewportOrgEx
/// 
/// offset the origin of the viewport associated with the device-context specified in the `hdc` parameter
pub use gdi::OffsetViewportOrgEx;

/// `#209` ScaleViewportExt
/// 
/// scale the extents of the viewport associated with the device-context specified in the `hdc` parameter
removed_item!(
    pub use gdi::ScaleViewportExt;
);

/// `#209` ScaleViewportExtEx
/// 
/// scale the extents of the viewport associated with the device-context specified in the `hdc` parameter
pub use gdi::ScaleViewportExtEx;

/// `#210` SetViewportExt
/// 
/// set the extents of the viewport associated with the devicecontext specified in the `hdc` parameter
removed_item!(
    pub use gdi::SetViewportExt;
);

/// `#210` SetViewportExtEx
/// 
/// set the extents of the viewport associated with the devicecontext specified in the `hdc` parameter
pub use gdi::SetViewportExtEx;

/// `#211` SetViewportOrg
/// 
/// set the horizontal and vertical coordinates of the origin of the viewport associated with device-context specified in the `hdc` parameter
removed_item!(
    pub use gdi::SetViewportOrg;
);

/// `#211` SetViewportOrgEx
/// 
/// set the horizontal and vertical coordinates of the origin of the viewport associated with device-context specified in the `hdc` parameter
pub use gdi::SetViewportOrgEx;

/// `#212` DPtoLP
/// 
/// converts device coordinates given in points into logical coordinates for the same device
pub use gdi::DPtoLP;

/// `#212` LPtoDP
/// 
/// takes logical coordinates and converts them into device coordinates (points)
pub use gdi::LPtoDP;

/// `#213` GetWindowExt
/// 
/// retrieve horizontal (x) and vertical (y) extents of the window associated with the device-context `hdc`
removed_item!(
    pub use gdi::GetWindowExt;
);

/// `#213` GetWindowExtEx
/// 
/// retrieve horizontal (x) and vertical (y) extents of the window associated with the device-context `hdc`
pub use gdi::GetWindowExtEx;

/// `#214` GetWindowOrg
/// 
/// retrieve horizontal (x) and vertical (y) origins of the window associated with the device-context `hdc`
removed_item!(
    pub use gdi::GetWindowOrg;
);

/// `#214` GetWindowOrgEx
/// 
/// retrieve horizontal (x) and vertical (y) origins of the window associated with the device-context `hdc`
pub use gdi::GetWindowOrgEx;

/// `#215` OffsetWindowOrg
/// 
/// modify the window origin for the device-context `hdc`, using horizontal offset `nXOffset` and vertical offset `nYOffset`
removed_item!(
    pub use gdi::OffsetWindowOrg;
);

/// `#215` OffsetWindowOrgEx
/// 
/// modify the window origin for the device-context `hdc`, using horizontal offset `nXOffset` and vertical offset `nYOffset`
pub use gdi::OffsetWindowOrgEx;

/// `#216` ScaleWindowExt
/// 
/// modify the window extents for the device-context `hdc`, using the horizontal and vertical numerators `nXNum` and `nYNum`, and the horizontal and vertical denominators `nXDenom` and `nYDenom`
removed_item!(
    pub use gdi::ScaleWindowExt;
);

/// `#216` ScaleWindowExtEx
/// 
/// modify the window extents for the device-context `hdc`, using the horizontal and vertical numerators `nXNum` and `nYNum`, and the horizontal and vertical denominators `nXDenom` and `nYDenom`
pub use gdi::ScaleWindowExtEx;

/// `#217` SetWindowExt
/// 
/// set the horizontal (x) and vertical (y) extents of the window associated with the device-context `hdc`
removed_item!(
    pub use gdi::SetWindowExt;
);

/// `#217` SetWindowExtEx
/// 
/// set the horizontal (x) and vertical (y) extents of the window associated with the device-context `hdc`
pub use gdi::SetWindowExtEx;

/// `#218` SetWindowOrg
/// 
/// set horizontal (x) and vertical (y) window origins of the device-context `hdc`
removed_item!(
    pub use gdi::SetWindowOrg;
);

/// `#218` SetWindowOrgEx
/// 
/// set horizontal (x) and vertical (y) window origins of the device-context `hdc`
pub use gdi::SetWindowOrgEx;

/// `#219` MapWindowPoints
/// 
/// maps a point from one window's coordinate space to another window's coordinate space
pub use gdi::MapWindowPoints;

/// `#220` WindowFromPoint
/// 
/// identifies the window that is displayed at a specific screen position
pub use winmsg::WindowFromPoint;

/// `#221` ChildWindowFromPoint
/// 
/// retrieves the handle of the first child window belonging to the given parent window and that is displayed at a specific location in the parent window's client area
pub use winmsg::ChildWindowFromPoint;

/// `#222` ClientToScreen
/// 
/// maps a window's logical coordinates to the screen's device coordinates
pub use gdi::ClientToScreen;

/// `#222` ScreenToClient
/// 
/// maps the screen's device coordinates to a window's logical coordinates
pub use gdi::ScreenToClient;

/// `#223` CombineRgn
/// 
/// combines regions given in `hSrcRgn1` and `hSrcRgn2` using the mode specified in the `nCombineMode` parameter
pub use gdi::CombineRgn;

/// `#224` CreateEllipticRgn
/// 
/// allocate storage for the region structure, initialize it to make an elliptical region, and return a handle to the new region
pub use gdi::CreateEllipticRgn;

/// `#224` CreateEllipticRgnIndirect
/// 
/// allocate storage for the region structure, initialize it to make an elliptical region, and return a handle to the new region
pub use gdi::CreateEllipticRgnIndirect;

/// `#225` CreatePolygonRgn
/// 
/// allocate storage for the region structure, initialize it to make a polygon region, and return a handle to the new region
pub use gdi::CreatePolygonRgn;

/// `#225` CreatePolyPolygonRgn
/// 
/// allocate storage for the region structure, initialize it to make a polygon region, and return a handle to the new region
pub use gdi::CreatePolyPolygonRgn;

/// `#226` CreateRectRgn
/// 
/// allocate storage for the region structure, initialize it to make an rectangular region, and return a handle to the new region
pub use gdi::CreateRectRgn;

/// `#226` CreateRectRgnIndirect
/// 
/// allocate storage for the region structure, initialize it to make an rectangular region, and return a handle to the new region
pub use gdi::CreateRectRgnIndirect;

/// `#227` CreateRoundRectRgn
/// 
/// allocates storage for the region structure, initializes it to make a roundedcorner rectangular region, and returns a handle to the new region
pub use gdi::CreateRoundRectRgn;

/// `#228` EqualRgn
/// 
/// compares two regions to determine if they are equal
pub use gdi::EqualRgn;

/// `#229` GetRgnBox
/// 
/// gets the bounding rectangle of the specified region
pub use gdi::GetRgnBox;

/// `#230` OffsetRgn
/// 
/// moves the region a specified distance
pub use gdi::OffsetRgn;

/// `#231` PtInRegion
/// 
/// determines if a point is located within a region
pub use gdi::PtInRegion;

/// `#232` RectInRegion
/// 
/// determines if any part of the rectangle is within the boundaries of the region
pub use gdi::RectInRegion;

/// `#233` SetRectRgn
/// 
/// takes the current region structure and changes it into a rectangular area
pub use gdi::SetRectRgn;

/// `#234` ExcludeClipRect
/// 
/// creates a new clipping region that consists of the existing clipping region minus the rectangle, specified by `nLeftRect`, `nTopRect`, `nRightRect` and `nBottomRect`
pub use gdi::ExcludeClipRect;

/// `#235` IntersectClipRect
/// 
/// creates a new clipping region by intersecting the current region and a rectangle, specified by `nLeftRect`, `nTopRect`, `nRightRect` and `nBottomRect`
pub use gdi::IntersectClipRect;

/// `#236` OffsetClipRect
/// 
/// moves the clipping region of the given device-context by the offsets, defined by the `nXOffset` and `nYOffset` parameter
pub use gdi::OffsetClipRgn;

/// `#237` SelectClipRgn
/// 
/// selects a copy of the region, specified by the `hrgn` parameter, as the current clipping region for the given device-context
pub use gdi::SelectClipRgn;

/// `#238` GetClipBox
/// 
/// gets the smallest rectangle that encloses the entire clipping region of the device-context specified by `hdc`
pub use gdi::GetClipBox;

/// `#239` CreateBrushIndirect
/// 
/// creates a brush using the brush attributes specified in a LOGBRUSH structure
pub use gdi::CreateBrushIndirect;

/// `#240` CreateDIBPatternBrush
/// 
/// creates a brush from a device-independent bitmap
pub use gdi::CreateDIBPatternBrush;

/// `#241` CreateHatchBrush
/// 
/// creates a brush of the specified pattern and color
pub use gdi::CreateHatchBrush;

/// `#242` CreateSolidBrush
/// 
/// creates a brush of the given color
pub use gdi::CreateSolidBrush;

/// `#243` CreatePen
/// 
/// creates a pen of the given style, width, and color
pub use gdi::CreatePen;

/// `#243` CreatePenIndirect
/// 
/// creates a pen using the width, color, and style information contained in a LOGPEN structure
pub use gdi::CreatePenIndirect;

/// `#244` GetBrushOrg
/// 
/// returns the origin of the brush that is currently selected in the specified device-context
removed_item!(
    pub use gdi::GetBrushOrg;
);

/// `#244` GetBrushOrgEx
/// 
/// returns the origin of the brush that is currently selected in the specified device-context
pub use gdi::GetBrushOrgEx;

/// `#245` SetBrushOrg
/// 
/// specifies the origin that will be given to the next brush that is selected into the specified device-context
removed_item!(
    pub use gdi::SetBrushOrg;
);

/// `#245a` SetBrushOrgEx
/// 
/// specifies the origin that will be given to the next brush that is selected into the specified device-context
pub use gdi::SetBrushOrgEx;

/// `#246` CreatePatternBrush
/// 
/// creates a brush pattern from the bitmap specified by `hbmp`
pub use gdi::CreatePatternBrush;

/// `#247` Arc
/// 
/// draw the corresponding graphical object into the specified device-context
pub use gdi::Arc;

/// `#247` Chord
/// 
/// draw the corresponding graphical object into the specified device-context
pub use gdi::Chord;

/// `#247` Pie
/// 
/// draw the corresponding graphical object into the specified device-context
pub use gdi::Pie;

/// `#248` LineDDA
/// 
/// produce the set of points which compose a straight line
pub use gdi::LineDDA;

/// `#248` LineDDAProc
/// 
/// an application-defined, exported call-back function of type LINEDDAPROC that is provided by the application to digest the stream of points (XPos, YPos) as they are produced
pub type LineDDAProc = opt_inner_type!(gdi::LINEDDAPROC);

/// `#249` LineTo
/// 
/// draws a straight line from the current position to the point indicated by the X and Y parameters which becomes the new position
pub use gdi::LineTo;

/// `#249` MoveTo
/// 
/// sets the current position in the specified device-context
removed_item!(
    pub use gdi::MoveTo;
);

/// `#249` MoveToEx
/// 
/// behaves the same as MoveTo(), except it includes another parameter
pub use gdi::MoveToEx;

/// `#249` Polyline
/// 
/// draws a series of straight lines
pub use gdi::Polyline;

/// `#250` Polygon
/// 
/// draw closed figures defined by a series of straight lines
pub use gdi::Polygon;

/// `#250` PolyPolygon
/// 
/// draws multiple polygons
pub use gdi::PolyPolygon;

/// `#251` Ellipse
/// 
/// draw simple closed figures into the specified device-context using the currently selected pen
pub use gdi::Ellipse;

/// `#251` Rectangle
/// 
/// draw simple closed figures into the specified device-context using the currently selected pen
pub use gdi::Rectangle;

/// `#251` RoundRect
/// 
/// draw simple closed figures into the specified device-context using the currently selected pen
pub use gdi::RoundRect;

/// `#252` FrameRgn
/// 
/// uses the brush specified by the hBrush parameter to draw a frame around the specified region
pub use gdi::FrameRgn;

/// `#252` FillRgn
/// 
/// similar to the PaintRgn() function, but instead, uses the brush specified by the `hBrush` parameter rather than the brush currently selected in the device-context
pub use gdi::FillRgn;

/// `#252` InvertRgn
///
/// inverts the colors (for example, black pixels become white pixels) within the region specified by the `hRegion` parameter
pub use gdi::InvertRgn;

/// `#252` PaintRgn
/// 
/// fills the specified region using the currently selected brush
pub use gdi::PaintRgn;

/// `#253` DrawFocusRect
///
/// draw a highlighted rectangle surrounding a focused object
pub use gdi::DrawFocusRect;

/// `#254` FillRect
/// 
/// uses the given brush to fill a rectangular area in the device-context
pub use gdi::FillRect;

/// `#254` FrameRect
/// 
/// uses the given brush to draw a frame around a rectangular area in the device-context
pub use gdi::FrameRect;

/// `#255` FloodFill
/// 
/// fill an area of screen using the currently selected brush
pub use gdi::FloodFill;

/// `#255` ExtFloodFill
/// 
/// fill an area of screen using the currently selected brush
pub use gdi::ExtFloodFill;

/// `#256` GetPixel
///
/// retrieve the RGB color value of a pixel
pub use gdi::GetPixel;

/// `#256` SetPixel
///
/// set the RGB color value of a pixel
pub use gdi::SetPixel;

/// `#257` CreateBitmap
/// 
/// create a bitmap of a specified format and dimension
pub use gdi::CreateBitmap;

/// `#257` CreateBitmapIndirect
/// 
/// create a bitmap of a specified format and dimension
pub use gdi::CreateBitmapIndirect;

/// `#258` CreateCompatibleBitmap
/// 
/// create a bitmap that is compatible with the given device-context (DC) specified in the `hdc` parameter
pub use gdi::CreateCompatibleBitmap;

/// `#258` CreateDiscardableBitmap
/// 
/// create a bitmap that is compatible with the given device-context (DC) specified in the `hdc` parameter, it can be discarded when it is not selected into any DC
pub use gdi::CreateDiscardableBitmap;

/// `#259` CreateDIBitmap
/// 
/// creates a device-specific bitmap from a device-independent specification
pub use gdi::CreateDIBitmap;

/// `#260` GetBitmapBits
/// 
/// retrieves the bits from the bitmap in device-dependent format.
pub use gdi::GetBitmapBits;

/// `#260` SetBitmapBits
/// 
/// sets the bits from the bitmap in device-dependent format.
pub use gdi::SetBitmapBits;

/// `#261` <N/A>
const _: () = ();

/// `#262` GetDIBits
/// 
/// retrieves the bits from a bitmap in thhe device-independent format
pub use gdi::GetDIBits;

/// `#262` SetDIBits
/// 
/// sets the bits into a bitmap in the device-independent format
pub use gdi::SetDIBits;

/// `#263` SetDIBitsToDevice
/// 
/// sets the device-independent bits directly into the device-context specified in the `hdc` parameter
pub use gdi::SetDIBitsToDevice;

/// `#264` StretchDIBits
/// 
/// copies the bits from the device-independent bitmap into the device-context specified in `hdc` parameter, stretching or compressing the data, if necessary
pub use gdi::StretchDIBits;

/// `#265` PatBlt
/// 
/// fills the rectangle in the specified device-context with the pattern
pub use gdi::PatBlt;

/// `#266` BitBlt
/// 
/// copy the bitmap from the source device-context (DC) specified in the `hdcSrc` parameter to the `hdcDest` destination device-context
pub use gdi::BitBlt;

/// `#266` StretchBlt
/// 
/// copy the bitmap from the source device-context (DC) specified in the `hdcSrc` parameter to the `hdcDest` destination device-context
pub use gdi::StretchBlt;

/// `#267` GetStretchBltMode
/// 
/// retrieve the bitmap stretching mode of the device-context `hdc`
pub use gdi::GetStretchBltMode;

/// `#267` SetStretchBltMode
/// 
/// set the bitmap stretching mode of the device-context `hdc`
pub use gdi::SetStretchBltMode;

/// `#268` GetBitMapDimension
/// 
/// returns the dimensions of the bitmap specified by `hbmp`
removed_item!(
    pub use gdi::GetBitmapDimension;
);

/// `#268` GetBitmapDimensionEx
/// 
/// returns the dimensions of the bitmap specified by `hbmp` and stores the dimension information in the POINT structure given in the `lpSize` parameter
pub use gdi::GetBitmapDimensionEx;

/// `#269` SetBitmapDimension
/// 
/// set the dimensions of the bitmap specified by `hbmp` and returns the previous dimensions of the bitmap in the function’s return value
removed_item!(
    pub use gdi::SetBitmapDimension;
);

/// `#269` SetBitmapDimensionEx
/// 
/// set the dimensions of the bitmap specified by `hbmp` and stores the old dimensions in a given POINT structure
pub use gdi::SetBitmapDimensionEx;

/// `#270` AddFontResource
/// 
/// adds a font to the font table that is available to all applications
pub use gdi::AddFontResourceW as AddFontResource;

/// `#271` RemoveFontResource
/// 
/// deletes a font from the font table that is available to all applications
pub use gdi::RemoveFontResourceW as RemoveFontResource;

/// `#272` CreateFont
/// 
/// creates the font according to the parameters it is passed
pub use gdi::CreateFontW as CreateFont;

/// `#272` CreateFontIndirect
/// 
/// creates the font, but uses a structure to encompass the parameters which are individually passed to `CreateFont()`
pub use gdi::CreateFontIndirectW as CreateFontIndirect;

/// `#273` EnumFonts
/// 
/// enumerate the fonts that are installed on the system
pub use gdi::EnumFontsW as EnumFonts;

/// `#273` EnumFontsProc
/// 
/// a application-defined, callback function of type `FONTENUMPROC`
pub type EnumFontsProc = opt_inner_type!(FONTENUMPROCW);

/// `#274` EnumFontFamilies
/// 
/// enumerate the fonts that are installed on the system
pub use gdi::EnumFontFamiliesW as EnumFontFamilies;

/// `#274` EnumFontFamProc
/// 
/// a application-defined, callback function of type FONTENUMPROC
pub type EnumFontFamProc = opt_inner_type!(FONTENUMPROCW);

/// `#275` GetCharWidth
/// 
/// find the widths of consecutive characters for the font currently selected into the device-context
pub use gdi::GetCharWidthW as GetCharWidth;

/// `#275` GetCharABCWidths
/// 
/// find the widths of consecutive characters for the font currently selected into the device-context, it only works for TrueType fonts and it returns data in logical units in a more detailed ABC structure
pub use gdi::GetCharABCWidthsW as GetCharABCWidths;

/// `#276` GetFontData
/// 
/// gets font-metric data for a scalable font
pub use gdi::GetFontData;

/// `#277` GetKerningPairs
/// 
/// retrieves the kerning pair information for the font currently selected into the device-context specified in the `hdc` parameter
pub use gdi::GetKerningPairsW as GetKerningPairs;

/// `#278` GetOutlineTextMetrics
/// 
/// gets the OUTLINETEXTMETRIC information for a TrueType font that is currently selected into the device-context passed to the function in the `hdc` parameter
pub use gdi::GetOutlineTextMetricsW as GetOutlineTextMetrics;

/// `#279` GetRasterizerCaps
/// 
/// returns flags that indicate whether TrueType fonts have been installed
pub use gdi::GetRasterizerCaps;

/// `#280` GetAspectRatioFilter
/// 
/// retrieves the aspect ratio filter for the current selection in the `hdc` parameter
removed_item!(
    pub use gdi::GetAspectRatioFilter;
);

/// `#280` GetAspectRatioFilterEx
/// 
/// retrieves the aspect ratio filter for the current selection in the `hdc` parameter
pub use gdi::GetAspectRatioFilterEx;

/// `#281` SetMapperFlags
/// 
/// change the method by which the font mapper converts a logical font to a physical font
pub use gdi::SetMapperFlags;

/// `#282` DrawText
/// 
/// draws `Count` bytes of `String` to the device-context specified in the `hdc` parameter using the device-context's output position, selected font, background and text colors
pub use gdi::DrawTextW as DrawText;

/// `#283` TextOut
/// 
/// draws `Count` bytes of a text string pointed to by the `String` parameter in the specified device-context using the `hdc`'s selected font, background and text colors
pub use gdi::TextOutW as TextOut;

/// `#283` ExtTextOut
/// 
/// provides the same basic functionality as the TextOut() function and offers three additional parameters to aid in output formatting
pub use gdi::ExtTextOutW as ExtTextOut;

/// `#283` TabbedTextOut
/// 
/// provides the same basic functionality as the TextOut() function and also has three additional parameters to support the expansion of tabs in the text string.
pub use gdi::TabbedTextOutW as TabbedTextOut;

/// `#284` GetTextExtent
/// 
/// determines the width and height, in logical units, of the text string pointed to by the String parameter of Count bytes using the specified device-context's selected font
removed_item!(
    pub use gdi::GetTextExtent;
);

/// `#284` GetTextExtentPoint
/// 
/// provides the same functionality as GetTextExtent(), but returns the width and height values in the SIZE structure specified in the function's `Size` parameter
pub use gdi::GetTextExtentPointW as GetTextExtentPoint;

/// `#284` GetTabbedTextExtent
/// 
/// provides the same functionality as GetTextExtent() and also has two additional parameters to support the expansion of tabs in String
pub use gdi::GetTabbedTextExtentW as GetTabbedTextExtent;

/// `#285` GetTextAlign
/// 
/// returns the specified device-context's text alignment characteristics
pub use gdi::GetTextAlign;

/// `#285` SetTextAlign
/// 
/// sets the text alignment characteristics for the specified device-context (DC)
pub use gdi::SetTextAlign;

/// `#286` SetTextColor
/// 
/// sets the specified device-context's (DC) active text color to `Color`.
pub use gdi::SetTextColor;

/// `#286` GetTextColor
/// 
/// determine a device-context's active text color
pub use gdi::GetTextColor;

/// `#287` GetTextCharacterExtra
/// 
/// determine a device-context's active extra-horizontal character space value
pub use gdi::GetTextCharacterExtra;

/// `#287` SetTextCharacterExtra
/// 
/// sets the specified device-context's active extra-horizontal character space value `ExtraSpace`
pub use gdi::SetTextCharacterExtra;

/// `#288` GetTextFace
/// 
/// determine the face name of a device-context's active font
pub use gdi::GetTextFaceW as GetTextFace;

/// `#289` GetTextMetrics
/// 
/// retrieve the font metric information about a device-context's active font
pub use gdi::GetTextMetricsW as GetTextMetrics;

/// `#290` GrayString
/// 
/// draws gray text in a specified device-context, `hdc`, using the brush handle specified in the `Brush` parameter and the solid gray system color defined by the constant COLOR_GRAYTEXT
pub use gdi::GrayStringW as GrayString;

/// `#290` GrayStringProc
/// 
/// a user-defined callback function of type GRAYSTRINGPROC
pub type GrayStringProc = opt_inner_type!(gdi::GRAYSTRINGPROC);

/// `#291` SetTextJustification
/// 
/// adds a space to the break characters in a string
pub use gdi::SetTextJustification;

/// `#292` AbortDoc
/// 
/// terminates the current print job
pub use xps::AbortDoc;

/// `#293` DeviceCapabilities
/// 
/// calls the printer device driver to determine its properties
pub use xps::DeviceCapabilitiesW as DeviceCapabilities;

/// `#294` DeviceMode
/// 
/// sets the printing mode for device
removed_item!(
    pub use printing::DeviceMode;
);

/// `#295` EndDoc
/// 
/// closes the current print job
pub use xps::EndDoc;

/// `#296` EndPage
/// 
/// informs the output device about the end of the current page
pub use xps::EndPage;

/// `#297` Escape
/// 
/// provides access to a device functionality not accessible through GDI
pub use xps::Escape;

/// `#298` ExtDeviceMode
/// 
/// retrieves and modifies the device initialization information
pub use printing::ExtDeviceMode;

/// `#299` GetDeviceCaps
/// 
/// gets information about a specific device
pub use gdi::GetDeviceCaps;

/// `#300` SetAbortProc
/// 
/// installs the user-defined procedure, AbortProc(), that allows a print job to be canceled at the time of spooling
pub use xps::SetAbortProc;

/// `#300` AbortProc
/// 
/// a user-defined, exported, printer callback function of type
pub type AbortProc = opt_inner_type!(xps::ABORTPROC);

/// `#301` SpoolFile
/// 
/// places the `File` parameter in the spooler queue
removed_item!(
    pub use printing::SpoolFile;
);

/// `#302` StartDoc
/// 
/// informs the output device about the beginning of the new print job
pub use xps::StartDocW as StartDoc;

/// `#303` StartPage
/// 
/// informs the output device about the beginning of the new page
pub use xps::StartPage;

/// `#304` QueryAbort
/// 
/// calls the AbortProc() callback function to determine whether printing should be terminated
removed_item!(
    pub use xps::QueryAbort;
);
