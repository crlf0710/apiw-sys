#![allow(unused_doc_comments)]
use windows_sys::Win32::Foundation as winsys_foundation;
use windows_sys::Win32::System::DataExchange as sysdx;
use windows_sys::Win32::UI::Controls as ctrls;
use windows_sys::Win32::UI::Input::KeyboardAndMouse as kbdmse;
use windows_sys::Win32::UI::WindowsAndMessaging as winmsg;
use windows_sys::Win32::Graphics::Gdi as gdi;

/// `#6` CallWindowProc
///
/// passes message information to the specified window procedure
pub use winmsg::CallWindowProcW as CallWindowProc;

/// `#7` DispatchMessage
///
/// dispatches a message to a window
pub use winmsg::DispatchMessageW as DispatchMessage;

/// `#8` GetMessage
///
/// retrieves a message from the application's message queue and places the message in an `MSG`` structure
pub use winmsg::GetMessageW as GetMessage;

/// `#8` PeekMessage
///
/// checks the application's message queue for a message and places the message (if any) in the specified `MSG`` structure
pub use winmsg::PeekMessageW as PeekMessage;

/// `#9` WaitMessage
///
/// suspends the application and waits until a new message is added to the application’s queue
pub use winmsg::WaitMessage;

/// `#10` GetMessagePos
///
/// returns a long value representing a cursor position, in screen coordinates, when the last message retrieved by the `GetMessage()` function occurs
pub use winmsg::GetMessagePos;

/// `#10` GetMessageTime
///
/// returns the message time for the last message retrieved by the function
pub use winmsg::GetMessageTime;

/// `#11` InSendMessage
///
/// determines whether the current window procedure is processing a message sent from another task by a call to the `SendMessage()` function
pub use winmsg::InSendMessage;

/// `#11` ReplyMessage
///
/// reply to a message sent through the SendMessage() function without returning control to the application that sent the message
pub use winmsg::ReplyMessage;

/// `#12` PostAppMessage
///
/// places a message in the message queue of the given task
removed_item!(
    pub use winmsg::PostAppMessage;
);

/// `#12` PostMessage
///
/// places a message in a window message queue
pub use winmsg::PostMessageW as PostMessage;

/// `#12` PostQuitMessage
///
/// posts a message to the system requesting an application to terminate execution
pub use winmsg::PostQuitMessage;

/// `#13` SendMessage
///
/// sends a message to the specified window or windows
pub use winmsg::SendMessageW as SendMessage;

/// `#14` SetMessageQueue
///
/// set the application's message queue size
pub use winmsg::SetMessageQueue;

/// `#15` TranslateAccelerator
///
/// processes accelerator keys for menu commands
pub use winmsg::TranslateAcceleratorW as TranslateAccelerator;

/// `#16` TranslateMDISysAccel
///
/// processes the accelerator keys of the given multiple document interface (MDI) child window
pub use winmsg::TranslateMDISysAccel;

/// `#17` TranslateMessage
///
/// translates virtual-key messages into character messages
pub use winmsg::TranslateMessage;

/// `#18` RegisterWindowMessage
///
/// create a custom window message or retrieve the identifier associated with an existing custom window message
pub use winmsg::RegisterWindowMessageW as RegisterWindowMessage;

/// `#19` GetMessageExtraInfo
///
/// gets extra information belonging to the last message found by the `GetMessage()` or `PeekMessage()` functions
pub use winmsg::GetMessageExtraInfo;

/// `#20` GetQueueStatus
///
/// determines whether any new messages were put in the message queue since the last time the `GetQueueStatus()`,
/// `GetMessage()`, or `PeekMessage()` functions were called
pub use winmsg::GetQueueStatus;

/// `#21` RegisterClass
///
/// registers a window class for use when creating other windows or class manipulation functions
pub use winmsg::RegisterClassW as RegisterClass;

/// `#21` UnregisterClass
///
/// removes a previously registered window class
pub use winmsg::UnregisterClassW as UnregisterClass;

/// `#22` GetClassInfo
///
/// retrieves information about a previously registered window class
pub use winmsg::GetClassInfoW as GetClassInfo;

/// `#23` GetClassName
///
/// retrieves the class name for a given window
pub use winmsg::GetClassNameW as GetClassName;

/// `#24` GetClassWord
///
/// retrieve a word value at the specified offset from extra memory associated with the class associated with the specified window
pub use winmsg::GetClassWord;

/// `#24` SetClassWord
///
/// set a word value at the specified offset from extra memory associated with the class associated with the specified window
pub use winmsg::SetClassWord;

/// `#25` GetClassLong
///
/// retrieve a long value at the specified offset from extra memory associated with the class associated with the specified window
pub use winmsg::GetClassLongW as GetClassLong;

/// `#25` SetClassLong
///
/// set a long value at the specified offset from extra memory associated with the class associated with the specified window
pub use winmsg::SetClassLongW as SetClassLong;

/// `#26` SetWindowLong
///
/// sets a value of `LONG`` in a window's extra memory
pub use winmsg::SetWindowLongW as SetWindowLong;

/// `#27` CreateWindow
///
/// make a window
pub use winmsg_polyfill::CreateWindowW as CreateWindow;

/// `#27a` CreateWindowEx
///
/// make a window
pub use winmsg::CreateWindowExW as CreateWindowEx;

/// `#28` DestroyWindow
///
/// destroys the specified window and all its children, if any
pub use winmsg::DestroyWindow;

/// `#29` WindowProc
///
/// an application-defined callback procedure that processes messages sent to the window
pub type WindowProc = opt_inner_type!(winmsg::WNDPROC);

/// `#30` DefDlgProc
///
/// performs default processing for any messages that a dialog box, with an application-defined window class, does not process
pub use winmsg::DefDlgProcW as DefDlgProc;

/// `#31` DefFrameProc
///
/// performs default processing for any messages that the window procedure of an MDI frame window does not process
pub use winmsg::DefFrameProcW as DefFrameProc;

/// `#32` DefMDIChildProc
///
/// performs default processing for any messages that the window procedure of an MDI child window does not process
pub use winmsg::DefMDIChildProcW as DefMDIChildProc;

/// `#33` DefWindowProc
///
/// performs default processing for any messages that an application-defined window procedure does not process
pub use winmsg::DefWindowProcW as DefWindowProc;

/// `#34` GetWindowWord
///
/// returns a WORD value from a window's extra memory
pub use winmsg::GetWindowWord;

/// `#35` GetWindowLong
///
/// returns a LONG value from a window's extra memory
pub use winmsg::GetWindowLongW as GetWindowLong;

/// `#36` SetWindowWord
///
/// sets the value of a WORD in a window's extra memory
pub use winmsg::SetWindowWord;

/// `#37` BeginDeferWindowPos
///
/// allocates a storage area for window-positioning information
pub use winmsg::BeginDeferWindowPos;

/// `#38` EndDeferWindowPos
///
/// uses the window-positioning information stored in the buffer to update the position of the windows
pub use winmsg::EndDeferWindowPos;

/// `#39` DeferWindowPos
///
/// fills a storage area with information for a window that is about to be moved, resized, shown, hidden, or activated
pub use winmsg::DeferWindowPos;

/// `#40` SetWindowPos
///
/// executes a single window-positioning request
pub use winmsg::SetWindowPos;

/// `#41` ShowWindow
///
/// sets the given window's show state
pub use winmsg::ShowWindow;

/// `#41` IsWindowVisible
///
/// retrieves the visibility state of the given window
pub use winmsg::IsWindowVisible;

/// `#42` ArrangeIconicWindows
///
/// arranges all iconic (minimized) child windows of the given parent window
pub use winmsg::ArrangeIconicWindows;

/// `#43` OpenIcon
///
/// activates and displays the given minimized window, restoring its original size and position (that is, the size and position the window had before it was minimized)
pub use winmsg::OpenIcon;

/// `#44` BringWindowToTop
///
/// brings the given window to the top of the windows stacking order
pub use winmsg::BringWindowToTop;

/// `#45` CloseWindow
///
/// minimizes the given window
pub use winmsg::CloseWindow;

/// `#46` IsIconic
///
/// determines whether the given window is minimized
pub use winmsg::IsIconic;

/// `#46` IsZoomed
///
/// determines whether the given window is maximized
pub use winmsg::IsZoomed;

/// `#47` ShowOwnedPopups
///
/// shows or hides all pop-up windows owned by the given window
pub use winmsg::ShowOwnedPopups;

/// `#48` IsWindow
///
/// determines whether the given window handle identifies the existing window
pub use winmsg::IsWindow;

/// `#49` IsWindowEnabled
///
/// retrieves the input status of the given window
pub use kbdmse::IsWindowEnabled;

/// `#49` EnableWindow
///
/// sets the input status of the given window
pub use kbdmse::EnableWindow;

/// `#50` GetActiveWindow
///
/// retrieves the active window handle
pub use kbdmse::GetActiveWindow;

/// `#50` SetActiveWindow
///
/// sets the active window handle
pub use kbdmse::SetActiveWindow;

/// `#51` GetCapture
///
/// retrieves the mouse capture window handle
pub use kbdmse::GetCapture;

/// `#51` SetCapture
///
/// sets the mouse capture window handle
pub use kbdmse::SetCapture;

/// `#51` ReleaseCapture
///
/// releases the mouse capture and restores normal input processing
pub use kbdmse::ReleaseCapture;

/// `#52` GetFocus
///
/// retrieves the input focus window handle
pub use kbdmse::GetFocus;

/// `#52` SetFocus
///
/// sets the input focus window handle
pub use kbdmse::SetFocus;

/// `#53` GetSysModalWindow
///
/// retrieves the handle of the system-modal window, if one exists
removed_item!(
    pub use kbdmse::GetSysModalWindow;
);

/// `#54` AnyPopup
///
/// indicates whether an owned, visible, top-level window exists on the desktop
pub use winmsg::AnyPopup;

/// `#55` GetLastActivePopup
///
/// retrieves the handle of the most recently active pop-up window owned by the given window
pub use winmsg::GetLastActivePopup;

/// `#56` IsChild
///
/// determines whether the given window is a child window or a descendant window of a given parent window
pub use winmsg::IsChild;

/// `#57` GetParent
///
/// retrieves the parent window of the given child window
pub use winmsg::GetParent;

/// `#57` SetParent
///
/// sets the parent window of the given child window
pub use winmsg::SetParent;

/// `#58` GetWindow
///
/// retrieves the handle of a window that has the specified relationship to the given window
pub use winmsg::GetWindow;

/// `#58` GetTopWindow
///
/// the same as calling GetWindow() with the GW_CHILD parameter
pub use winmsg::GetTopWindow;

/// `#58` GetNextWindow
///
/// the same as calling the GetWindow() function with the GW_HWNDNEXT or GW_HWNDPREV flags
removed_item!(
    pub use winmsg::GetNextWindow;
);

/// `#59` MoveWindow
///
/// moves or changes the size of a window
pub use winmsg::MoveWindow;

/// `#60` GetDesktopWindow
///
/// get the window handle of the desktop window
pub use winmsg::GetDesktopWindow;

/// `#61` GetWindowPlacement
///
/// identifies the window's show state (normal, maximized, minimized) and the show state positions and stores the information in a given WINDOWPLACEMENT structure
pub use winmsg::GetWindowPlacement;

/// `#61` SetWindowPlacement
///
/// changes the window's show state (normal, maximized, minimized) and the show state positions using the information supplied in the given WINDOWPLACEMENT structure
pub use winmsg::SetWindowPlacement;

/// `#62` AdjustWindowRect
///
/// calculate the size of a window given information about the window's components and styles
pub use winmsg::AdjustWindowRect;

/// `#62` AdjustWindowRectEx
///
/// calculate the size of a window given information about the window's components and styles
pub use winmsg::AdjustWindowRectEx;

/// `#63` GetClientRect
///
/// returns the coordinates of window's client area
pub use winmsg::GetClientRect;

/// `#63` GetWindowRect
///
/// returns a window's screen coordinates relative to the upper-left corner of the display
pub use winmsg::GetWindowRect;

/// `#64` GetWindowText
///
/// retrieves a window's title or the text within a control and copies it into a buffer
pub use winmsg::GetWindowTextW as GetWindowText;

/// `#64` GetWindowTextLength
///
/// returns the size, in bytes, of a window's title or the text within a control
pub use winmsg::GetWindowTextLengthW as GetWindowTextLength;

/// `#64` SetWindowText
///
/// changes a window's title or sets the text within a control
pub use winmsg::SetWindowTextW as SetWindowText;

/// `#65` EnumWindows
///
/// enumerates all parent windows
pub use winmsg::EnumWindows;

/// `#65` EnumWindowsProc
///
/// an exported, user-defined, callback function of type WNDENUMPROC whose address is passed to the EnumWindows() function
pub type EnumWindowsProc = opt_inner_type!(winmsg::WNDENUMPROC);

/// `#66` EnumChildWindows
///
/// enumerates all of the parent window's child windows
pub use winmsg::EnumChildWindows;

/// `#66` EnumChildProc
///
/// an exported, user-defined, callback function of type WNDENUMPROC whose address is passed to the EnumChildWindows() function
pub type EnumChildProc = opt_inner_type!(winmsg::WNDENUMPROC);

/// `#67` FindWindow
///
/// searches for a window using the following criteria: window's class name and window's title
pub use winmsg::FindWindowW as FindWindow;

/// `#68` AppendMenu
///
/// appends a new item to the end of the menu
pub use winmsg::AppendMenuW as AppendMenu;

/// `#68` InsertMenu
///
/// inserts a new item before the item specified in the `uiPosition` parameter as determined by `uiFlags`
pub use winmsg::InsertMenuW as InsertMenu;

/// `#68` ModifyMenu
///
/// changes the existing menu item specified in uiPosition
pub use winmsg::ModifyMenuW as ModifyMenu;

/// `#69` RemoveMenu
///
/// removes a pop-up menu item from a menu
pub use winmsg::RemoveMenu;

/// `#69` DeleteMenu
///
/// removes an item from a menu
pub use winmsg::DeleteMenu;

/// `#69` DestroyMenu
///
/// destroys the menu handle specified in the `hMenu` parameter and frees all the memory it uses
pub use winmsg::DestroyMenu;

/// `#70` CreateMenu
///
/// creates a new menu
pub use winmsg::CreateMenu;

/// `#70` CreatePopupMenu
///
/// creates a new pop-up menu
pub use winmsg::CreatePopupMenu;

/// `#71` GetMenu
///
/// obtains the handle of the menu associated with the window specified in the `hWnd` parameter
pub use winmsg::GetMenu;

/// `#72` DrawMenuBar
///
/// redraws the menu bar of the window specified in the `hWnd` parameter
pub use winmsg::DrawMenuBar;

/// `#73` GetSystemMenu
///
/// retrieves the handle of the system menu for the window specified in the `hWnd` parameter
pub use winmsg::GetSystemMenu;

/// `#74` CheckMenuItem
///
/// change the state of a menu item from the menu specified in the `hMenu` parameter
pub use winmsg::CheckMenuItem;

/// `#74` EnableMenuItem
///
/// change the state of a menu item from the menu specified in the `hMenu` parameter
pub use winmsg::EnableMenuItem;

/// `#74` HiliteMenuItem
///
/// change the state of a menu item from the menu specified in the `hMenu` parameter
pub use winmsg::HiliteMenuItem;

/// `#75` GetMenuItemID
///
/// obtains the menu item identifier of an item from a menu specified in the `hMenu` parameter
pub use winmsg::GetMenuItemID;

/// `#75` GetSubMenu
///
/// retrieves a handle of a pop-up menu that is an item on a menu specified by `hMenu`
pub use winmsg::GetSubMenu;

/// `#76` GetMenuState
///
/// returns the flags for a menu item on the menu specified in the `hMenu` parameter
pub use winmsg::GetMenuState;

/// `#76` GetMenuString
///
/// retrieves the contents string of a menu item from the menu specified in the `hMenu` parameter and copies it into the buffer passed to it in the `lpString` parameter
pub use winmsg::GetMenuStringW as GetMenuString;

/// `#77` GetMenuItemCount
///
/// returns the item count
pub use winmsg::GetMenuItemCount;

/// `#78` GetMenuCheckMarkDimensions
///
/// retrieves the size of the default check mark bitmap
pub use winmsg::GetMenuCheckMarkDimensions;

/// `#79` SetMenuItemBitmaps
///
/// sets the custom check mark bitmaps for a menu item from the menu specified in the `hMenu` parameter
pub use winmsg::SetMenuItemBitmaps;

/// `#80` TrackPopupMenu
///
/// displays the pop-up menu handle of the menu specified in the `hMenu` parameter and tracks the selection events resulting from mouse or keyboard input to the specified menu and its sub-menus
pub use winmsg::TrackPopupMenu;

/// `#81` SetMenu
///
/// associates a menu with a window specified in the `hWnd` parameter
pub use winmsg::SetMenu;

/// `#82` IsMenu
///
/// identifies whether the given handle is a menu handle
pub use winmsg::IsMenu;

/// `#83` GetScrollPos
///
/// returns the current position of the specified scrollbar
pub use winmsg::GetScrollPos;

/// `#83` SetScrollPos
///
/// sets the current position of a scrollbar, possibly redrawing it in the process
pub use ctrls::SetScrollPos;

/// `#84` GetScrollRange
///
/// returns the range of the specified scrollbar
pub use winmsg::GetScrollRange;

/// `#84` SetScrollRange
///
/// sets the range of the specified scrollbar
pub use ctrls::SetScrollRange;

/// `#85` ShowScrollBar
///
/// shows or hides a scrollbar
pub use ctrls::ShowScrollBar;

/// `#86` ScrollWindow
///
/// scrolls what is shown in a window's client area
pub use winmsg::ScrollWindow;

/// `#87` EnableScrollBar
///
/// enables or disables one or both of the arrows of the scroll bar
pub use ctrls::EnableScrollBar;

/// `#88` ScrollDC
///
/// scrolls the given device-context horizontally or vertically
pub use winmsg::ScrollDC;

/// `#89` ScrollWindowEx
///
/// scrolls what is shown in a window's client area and is an extension of the ScrollWindow() function
pub use winmsg::ScrollWindowEx;

/// `#90` CreateCaret
///
/// creates a new image for the system caret
pub use winmsg::CreateCaret;

/// `#90` DestroyCaret
///
/// destroys the current caret image
pub use winmsg::DestroyCaret;

/// `#91` GetCaretBlinkTime
///
/// returns the length of time required for the caret blink
pub use winmsg::GetCaretBlinkTime;

/// `#91` SetCaretBlinkTime
///
/// sets the length of time required for the caret blink
pub use winmsg::SetCaretBlinkTime;

/// `#92` GetCaretPos
///
/// queries the current position of the caret
pub use winmsg::GetCaretPos;

/// `#92` SetCaretPos
///
/// sets the current caret position
pub use winmsg::SetCaretPos;

/// `#93` HideCaret
///
/// removes the caret from the screen if it has been called at least as many times as the `ShowCaret()` function
pub use winmsg::HideCaret;

/// `#93` ShowCaret
///
/// displays the caret on the screen if it has been called more times than the `HideCaret()` function
pub use winmsg::ShowCaret;

/// `#94` CreateCursor
///
/// creates a new cursor
pub use winmsg::CreateCursor;

/// `#94` DestroyCursor
///
/// destroys a cursor
pub use winmsg::DestroyCursor;

/// `#95` LoadCursor
///
/// loads a cursor from an application or DLL resource script
pub use winmsg::LoadCursorW as LoadCursor;

/// `#96` GetCursorPos
///
/// determines the current position of the cursor
pub use winmsg::GetCursorPos;

/// `#96` SetCursorPos
///
/// changes the cursor's current position
pub use winmsg::SetCursorPos;

/// `#97` ShowCursor
///
/// shows and hides the cursor
pub use winmsg::ShowCursor;

/// `#98` GetCursor
///
/// returns the handle of the current cursor
pub use winmsg::GetCursor;

/// `#98` SetCursor
///
/// changes the current cursor image
pub use winmsg::SetCursor;

/// `#99` ClipCursor
///
/// constrains the cursor to the specified region on the screen
pub use winmsg::ClipCursor;

/// `#100` GetClipCursor
///
/// returns the screen coordinates of the cursor's bounding rectangle after the previous call to the ClipCursor() function
pub use winmsg::GetClipCursor;

/// `#101` CopyCursor
///
/// makes a copy of the cursor
removed_item!(
    pub use winmsg::CopyCursor;
);

/// `#102` SetProp
///
/// add entries from the property list of the window specified by the `hWnd` parameter
pub use winmsg::SetPropW as SetProp;

/// `#102` GetProp
///
/// retrieve entries from the property list of the window specified by the `hWnd` parameter
pub use winmsg::GetPropW as GetProp;

/// `#103` RemoveProp
///
/// removes an entry from the property list of the window specified by the `hWnd` parameter
pub use winmsg::RemovePropW as RemoveProp;

/// `#104` EnumProps
///
/// enumerates all entries in the property list of the window specified by the `hWnd` parameter
pub use winmsg::EnumPropsW as EnumProps;

/// `#105` EnumPropsProc
///
/// an application-defined callback function used by EnumProps()
pub type EnumPropsProc = opt_inner_type!(winmsg::PROPENUMPROCW);

/// `#106` GetClipboardViewer
///
/// get the handle of the first window in the clipboard's window chain
pub use sysdx::GetClipboardViewer;

/// `#107` SetClipboardViewer
///
/// add a window to the clipboard's window chain
pub use sysdx::SetClipboardViewer;

/// `#108` ChangeClipboardChain
///
/// remove a window from the clipboard's window chain
pub use sysdx::ChangeClipboardChain;

/// `#109` OpenClipboard
///
/// opens the clipboard and prevents other applications from modifying it until it is closed
pub use sysdx::OpenClipboard;

/// `#110` GetOpenClipboardWindow
///
/// returns the handle of the window that is associated with an open clipboard
pub use sysdx::GetOpenClipboardWindow;

/// `#111` CloseClipboard
///
/// closes the clipboard and allows other applications to open the clipboard for their own use
pub use sysdx::CloseClipboard;

/// `#112` EmptyClipboard
///
/// frees any handle associated with the data in an open clipboard and assigns the ownership of the clipboard to the window that is associated with the open clipboard
pub use sysdx::EmptyClipboard;

/// `#113` GetClipboardOwner
///
/// returns the handle of the window that owns the clipboard
pub use sysdx::GetClipboardOwner;

/// `#114` CountClipboardFormats
///
/// returns the number of clipboard formats used by the data in the clipboard
pub use sysdx::CountClipboardFormats;

/// `#115` EnumClipboardFormats
///
/// returns the format identifiers for data in the clipboard
pub use sysdx::EnumClipboardFormats;

/// `#116` GetPriorityClipboardFormat
///
/// accepts a list of clipboard format identifiers and returns the identifier of the first clipboard format for which data exists in the clipboard
pub use sysdx::GetPriorityClipboardFormat;

/// `#117` IsClipboardFormatAvailable
///
/// determines whether the clipboard contains data of a specific clipboard data format
pub use sysdx::IsClipboardFormatAvailable;

/// `#118` RegisterClipboardFormat
///
/// registers a new clipboard format using the format name supplied in the function's FormatName parameter
pub use sysdx::RegisterClipboardFormatW as RegisterClipboardFormat;

/// `#118` GetClipboardFormatName
///
/// copies the name of a registered format into a buffer
pub use sysdx::GetClipboardFormatNameW as GetClipboardFormatName;

/// `#119` GetClipboardData
///
/// returns the handle for clipboard data of a specfic type that is in the clipboard
pub use sysdx::GetClipboardData;

/// `#119` SetClipboardData
///
/// places clipboard data into an opened clipboard
pub use sysdx::SetClipboardData;

/// `#120` CallWndProc
///
/// called by the system whenever a SendMessage() function is called
pub type CallWndProc = opt_inner_type!(winmsg::HOOKPROC);

/// `#121` GetMsgProc
///
/// called by the system when a GetMessage() function has fetched a message from the application queue
pub type GetMsgProc = opt_inner_type!(winmsg::HOOKPROC);

/// `#122` MessageProc
///
/// called by the system after a dialog box, message box, or menu has fetched a message that has not been processed
pub type MessageProc = opt_inner_type!(winmsg::HOOKPROC);

/// `#123` SysMsgProc
///
/// called by the system after a dialog box, message box, or menu has fetched a message but before the message has been processed
pub type SysMsgProc = opt_inner_type!(winmsg::HOOKPROC);

/// `#124` AddAtom
///
/// add the null-terminated string pointed to by lpcstr to the local and global atom tables respectively
pub use sysdx::AddAtomW as AddAtom;

/// `#124` GlobalAddAtom
///
/// add the null-terminated string pointed to by lpcstr to the local and global atom tables respectively
pub use sysdx::GlobalAddAtomW as GlobalAddAtom;

/// `#125` DeleteAtom
///
/// decrement the reference count of the atom specified by the value, atm
pub use sysdx::DeleteAtom;

/// `#125` GlobalDeleteAtom
///
/// decrement the reference count of the atom specified by the value, atm
pub use sysdx::GlobalDeleteAtom;

/// `#126` FindAtom
///
/// search their respective atom tables for the string specified by `lpcstr`
pub use sysdx::FindAtomW as FindAtom;

/// `#126` GlobalFindAtom
///
/// search their respective atom tables for the string specified by `lpcstr`
pub use sysdx::GlobalFindAtomW as GlobalFindAtom;

/// `#127` GetAtomName
///
/// get a copy of the atom's string, referenced by `atm`, from their respective atom tables
pub use sysdx::GetAtomNameW as GetAtomName;

/// `#127` GlobalGetAtomName
///
/// get a copy of the atom's string, referenced by `atm`, from their respective atom tables
pub use sysdx::GlobalGetAtomNameW as GlobalGetAtomName;

/// `#128` InitAtomTable
///
/// initializes the local atom table to the number of entries specified by `cTableEntries`
pub use sysdx::InitAtomTable;

/// `#129` CheckDlgButton
///
/// set the state of a button control
pub use ctrls::CheckDlgButton;

/// `#130` CheckRadioButton
///
/// checks one radio button from a group and removes check marks from any other radio buttons in the group
pub use ctrls::CheckRadioButton;

/// `#131` CreateDialog
///
/// launch a modeless dialog box
pub use winmsg_polyfill::CreateDialogW as CreateDialog;

/// `#131` CreateDialogIndirect
///
/// launch a modeless dialog box
pub use winmsg_polyfill::CreateDialogIndirectW as CreateDialogIndirect;

/// `#132` CreateDialogParam
///
/// create a modeless dialog, allowing a value to be passed to the dialog procedure in the WM_INITDIALOG message
pub use winmsg::CreateDialogParamW as CreateDialogParam;

/// `#132` CreateDialogIndirectParam
///
/// create a modeless dialog, allowing a value to be passed to the dialog procedure in the WM_INITDIALOG message
pub use winmsg::CreateDialogIndirectParamW as CreateDialogIndirectParam;

/// `#133` DialogBox
///
/// create modal dialog boxes
pub use winmsg_polyfill::DialogBoxW as DialogBox;

/// `#133` DialogBoxIndirect
///
/// create modal dialog boxes
pub use winmsg_polyfill::DialogBoxIndirectW as DialogBoxIndirect;

/// `#134` DialogBoxIndirectParam
/// 
/// create modal dialog boxes with an initialization parameter
pub use winmsg::DialogBoxIndirectParamW as DialogBoxIndirectParam;

/// `#134` DialogBoxParam
/// 
/// create modal dialog boxes with an initialization parameter
pub use winmsg::DialogBoxParamW as DialogBoxParam;

/// `#135` DlgDirList
/// 
/// fills controls in a dialog box with information about a directory
pub use ctrls::DlgDirListW as DlgDirList;

/// `#135` DlgDirListComboBox
/// 
/// fills controls in a dialog box with information on a directory
pub use ctrls::DlgDirListComboBoxW as DlgDirListComboBox;

/// `#136` DlgDirSelect
/// 
/// return information on files selected from controls filled with the DlgDirList() function
removed_item!(
    pub use ctrls::DlgDirSelectW as DlgDirSelect;
);

/// `#136` DlgDirSelectComboBox
/// 
/// return information on files selected from controls filled with the DlgDirListComboBox() function
removed_item!(
    pub use ctrls::DlgDirSelectComboBoxW as DlgDirSelectComboBox;
);

/// `#136a` DlgDirSelectComboBoxEx
/// 
/// return information on files selected from controls filled with the DlgDirListComboBox() function
pub use ctrls::DlgDirSelectComboBoxExW as DlgDirSelectComboBoxEx;

/// `#137` EndDialog
/// 
/// destroys a modal dialog box and causes the DialogBox() function that created it to return
pub use winmsg::EndDialog;

/// `#138` GetDialogBaseUnits
/// 
/// returns information on the current dialog-coordinate units
pub use winmsg::GetDialogBaseUnits;

/// `#139` GetDlgCtrlID
/// 
/// returns the dialog-control identifier of a control in a dialog box or of any child window with an identifier
pub use winmsg::GetDlgCtrlID;

/// `#140` GetDlgItem
/// 
/// returns the window handle of a control in a dialog box, or of another child window
pub use winmsg::GetDlgItem;

/// `#141` GetDlgItemInt
/// 
/// returns the integer value stored in the text of a control
pub use winmsg::GetDlgItemInt;

/// `#141` SetDlgItemInt
/// 
/// sets the text of a control to contain an integer value, such as the string "123" from the integer 123
pub use winmsg::SetDlgItemInt;

/// `#142` GetDlgItemText
/// 
/// retrieves text from a control in a dialog box or another child window
pub use winmsg::GetDlgItemTextW as GetDlgItemText;

/// `#142` SetDlgItemText
/// 
/// sets the text of a control in a dialog box or another child window
pub use winmsg::SetDlgItemTextW as SetDlgItemText;

/// `#143` GetNextDlgGroupItem
/// 
/// return the next dialog control which is in the current group of dialog controls
pub use winmsg::GetNextDlgGroupItem;

/// `#143` GetNextDlgTabItem
/// 
/// return the next dialog control which is the next control that is a tab-stop
pub use winmsg::GetNextDlgTabItem;

/// `#144` IsDialogMessage
/// 
/// determines whether a message is intended for a modeless dialog box and dispatches it, if it is
pub use winmsg::IsDialogMessageW as IsDialogMessage;

/// `#145` IsDlgButtonChecked
/// 
/// determines whether a button control, such as a check box or radio button, is checked
pub use ctrls::IsDlgButtonChecked;

/// `#146` MapDialogRect
/// 
/// converts dialog units to screen units
pub use winmsg::MapDialogRect;

/// `#147` SendDlgItemMessage
/// 
/// sends a message to a control in a dialog box, or another child window
pub use winmsg::SendDlgItemMessageW as SendDlgItemMessage;

/// `#148` DlgDirSelectEx
/// 
/// return information on files selected from controls filled with the DlgDirList() function
pub use ctrls::DlgDirSelectExW as DlgDirSelectEx;

/// `#149` DialogProc
/// 
/// a callback function, defined by the application, that processes messages that are sent to a modeless dialog box
pub type DialogProc = opt_inner_type!(winmsg::DLGPROC);

/// `#150` BeginPaint
/// 
/// prepares the windows identified by `hwnd` for painting and fills the `lpps` parameter with the necessary information to point to the appropriate PAINTSTRUCT structure.
pub use gdi::BeginPaint;

/// `#151` EndPaint
/// 
/// called at the end of painting to the window specified by `hwnd`
pub use gdi::EndPaint;

/// `#152` ExcludeUpdateRgn
/// 
/// prevents a region specified by `hdc` from being updated when the `hwnd` window is redrawn
pub use gdi::ExcludeUpdateRgn;

/// `#153` GetUpdateRect
/// 
/// gets the coordinates of the smallest rectangle that completely encloses a region of the `hwnd` window that is updated
pub use gdi::GetUpdateRect;

/// `#154` GetUpdateRgn
/// 
/// gets the coordinates of the update region of a window specified by `hwnd`
pub use gdi::GetUpdateRgn;

/// `#155` InvertRect
/// 
/// inverts the pixels in a rectangular area of the device-context by performing a logical NOT operation on the each of the pixels' bits
pub use gdi::InvertRect;

/// `#156` UpdateWindow
/// 
/// updates a non-empty window identified by `hwnd`, by sending the WM_PAINT message to it
pub use gdi::UpdateWindow;

/// `#157` ValidateRgn
/// 
/// removes a region of a window's client area from the window's current update region
pub use gdi::ValidateRgn;

/// `#157` InvalidateRgn
/// 
/// adds a region of a window's client area to the window's current update region
pub use gdi::InvalidateRgn;

/// `#158` RedrawWindow
/// 
/// updates the specified region or rectangle in the client area of the given window
pub use gdi::RedrawWindow;

/// `#159` LockWindowUpdate
/// 
/// enables or disables a drawing in the window specified by the `hndlwndLock` parameter
pub use gdi::LockWindowUpdate;

/// `#160` GetMapMode
/// 
/// retrieves the current mapping mode for the specified device-context
pub use gdi::GetMapMode;

/// `#160` SetMapMode
/// 
/// sets the current mapping mode for the specified device-context
pub use gdi::SetMapMode;

/// `#161` GetPolyFillMode
/// 
/// retrieves the current polygon filling mode for the specified device-context
pub use gdi::GetPolyFillMode;

/// `#161` SetPolyFillMode
/// 
/// sets the current polygon filling mode for the specified device-context
pub use gdi::SetPolyFillMode;

/// `#162` GetROP2
/// 
/// retrieves the current drawing mode for the specified device-context
pub use gdi::GetROP2;

/// `#162` SetROP2
/// 
/// sets the current drawing mode for the specified device-context
pub use gdi::SetROP2;

/// `#163` GetBkColor
/// 
/// returns the current background color for the given device-context
pub use gdi::GetBkColor;

/// `#163` SetBkColor
/// 
/// sets the current background color for the given device-context
pub use gdi::SetBkColor;

/// `#164` GetBkMode
/// 
/// returns the background mode for the device-context
pub use gdi::GetBkMode;

/// `#164` SetBkMode
/// 
/// sets the background mode for the device-context
pub use gdi::SetBkMode;

/// `#165` GetBoundsRect
/// 
/// returns the accumulated bounding rectangle in `lprcBounds` for the given device-context
pub use gdi::GetBoundsRect;

/// `#165` SetBoundsRect
/// 
/// controls the bounding rectangle accumulation
pub use gdi::SetBoundsRect;

/// `#166` GetCurrentPosition
/// 
/// retrieve the logical coordinates of the current position
removed_item!(
    pub use gdi::GetCurrentPosition;
);

/// `#166` GetCurrentPositionEx
/// 
/// retrieve the logical coordinates of the current position
pub use gdi::GetCurrentPositionEx;

/// `#167` InvalidateRect
/// 
/// adds the rectangle, specified by `lprc` parameter, to the window's update region
pub use gdi::InvalidateRect;

/// `#167` ValidateRect
/// 
/// validates the rectangular part of the client area, specified by `lprc` parameter by removing that rectangle from the window's update region
pub use gdi::ValidateRect;

mod winmsg_polyfill {
    #![allow(non_snake_case)]
    use super::winmsg;
    use super::winsys_foundation;

    #[inline]
    pub unsafe extern "system" fn CreateWindowW(
        lpclassname: windows_sys::core::PCWSTR,
        lpwindowname: windows_sys::core::PCWSTR,
        dwstyle: winmsg::WINDOW_STYLE,
        x: i32,
        y: i32,
        nwidth: i32,
        nheight: i32,
        hwndparent: winsys_foundation::HWND,
        hmenu: winmsg::HMENU,
        hinstance: winsys_foundation::HINSTANCE,
        lpparam: *const core::ffi::c_void,
    ) -> winsys_foundation::HWND {
        unsafe {
            winmsg::CreateWindowExW(
                0,
                lpclassname,
                lpwindowname,
                dwstyle,
                x,
                y,
                nwidth,
                nheight,
                hwndparent,
                hmenu,
                hinstance,
                lpparam,
            )
        }
    }

    pub unsafe extern "system" fn CreateDialogW(
        hinstance: winsys_foundation::HINSTANCE,
        lptemplatename: windows_sys::core::PCWSTR,
        hwndparent: winsys_foundation::HWND,
        lpdialogfunc: winmsg::DLGPROC,
    ) -> winsys_foundation::HWND {
        unsafe {
            winmsg::CreateDialogParamW(hinstance, lptemplatename, hwndparent, lpdialogfunc, 0)
        }
    }

    pub unsafe extern "system" fn CreateDialogIndirectW(
        hinstance: winsys_foundation::HINSTANCE,
        lptemplate: *const winmsg::DLGTEMPLATE,
        hwndparent: winsys_foundation::HWND,
        lpdialogfunc: winmsg::DLGPROC,
    ) -> winsys_foundation::HWND {
        unsafe {
            winmsg::CreateDialogIndirectParamW(hinstance, lptemplate, hwndparent, lpdialogfunc, 0)
        }
    }

    pub unsafe extern "system" fn DialogBoxW(
        hinstance: winsys_foundation::HINSTANCE,
        lptemplatename: windows_sys::core::PCWSTR,
        hwndparent: winsys_foundation::HWND,
        lpdialogfunc: winmsg::DLGPROC,
    ) -> isize {
        unsafe { winmsg::DialogBoxParamW(hinstance, lptemplatename, hwndparent, lpdialogfunc, 0) }
    }

    pub unsafe extern "system" fn DialogBoxIndirectW(
        hinstance: winsys_foundation::HINSTANCE,
        hdialogtemplate: *const winmsg::DLGTEMPLATE,
        hwndparent: winsys_foundation::HWND,
        lpdialogfunc: winmsg::DLGPROC,
    ) -> isize {
        unsafe {
            winmsg::DialogBoxIndirectParamW(hinstance, hdialogtemplate, hwndparent, lpdialogfunc, 0)
        }
    }
}

// To Be Added: #62-#167
