use crate::{
    Id,
    input::{KeyCode, KeyMod, MouseButton},
    math::{Rational, Recti, Vector2i, Vector2u},
    window::{Display, DisplayOrientation, Window},
};

mod from;

/// A specific event kind that can pushed into an [`EventQueue`](crate::EventQueue)
#[derive(Debug, Clone, PartialEq)]
pub enum EventKind<UserEvent: 'static + Send> {
    /**
     *** GENERAL EVENTS ***
     **/

    /// The process has been requested to be shutdown
    Quit,

    /**
     *** DISPLAY EVENTS ***
     **/

    /// A new [`Display`] was added
    DisplayAdded {
        /// The ID of the newly added [`Display`]
        id: Id<Display<'static, UserEvent>>,
    },

    /// A new [`Display`] was removed
    DisplayRemoved {
        /// The ID of the removed [`Display`]
        id: Id<Display<'static, UserEvent>>,
    },

    /// A [`Display`] was moved
    DisplayMoved {
        /// The ID of the moved [`Display`]
        id: Id<Display<'static, UserEvent>>,

        /// The new position of the [`Display`]
        new_position: Vector2i,
    },

    /// A [`Display`] was resized
    DisplayResized {
        /// The ID of the resized [`Display`]
        id: Id<Display<'static, UserEvent>>,
        /// The new size of the [`Display`]
        new_size: Vector2u,
    },

    /// A [`Display`]'s work area changed
    DisplayWorkAreaChanged {
        /// The ID of the changed [`Display`]
        id: Id<Display<'static, UserEvent>>,

        /// The new work area of the [`Display`]
        new_work_area: Recti,
    },

    /// A [`Display`]'s refresh rate changed
    DisplayRefreshRateChanged {
        /// The ID of the changed [`Display`]
        id: Id<Display<'static, UserEvent>>,

        /// The new refresh rate of the [`Display`]
        new_refresh_rate: Rational,
    },

    /// A [`Display`] was rotated
    DisplayRotated {
        /// The ID of the rotated [`Display`]
        id: Id<Display<'static, UserEvent>>,

        /// The new orientation of the [`Display`]
        new_orientation: DisplayOrientation,
    },

    /// A [`Display`]'s content scale changed
    DisplayContentScaleChanged {
        /// The ID of the changed [`Display`]
        id: Id<Display<'static, UserEvent>>,

        /// The new content scale of the [`Display`]
        new_content_scale: f32,
    },

    /**
     *** WINDOW EVENTS ***
     **/

    /// A [`Window`] was requested to be closed
    WindowCloseRequest {
        /// The ID of the [`Window`] that is requesting to be closed
        id: Id<Window<UserEvent>>,
    },

    /// A [`Window`] was resized
    WindowResized {
        /// The ID of the resized [`Window`]
        id: Id<Window<UserEvent>>,

        /// The new size of the [`Window`]
        new_size: Vector2u,
    },

    /// A [`Window`] was moved
    WindowMoved {
        /// The ID of the moved [`Window`]
        id: Id<Window<UserEvent>>,

        /// The new position of the [`Window`]
        new_position: Vector2i,
    },

    /// A [`Window`] was minimized
    WindowMinimized {
        /// The ID of the minimized [`Window`]
        id: Id<Window<UserEvent>>,
    },

    /// A [`Window`] was maximized
    WindowMaximized {
        /// The ID of the maximized [`Window`]
        id: Id<Window<UserEvent>>,
    },

    /// A [`Window`] was restored
    WindowRestored {
        /// The ID of the restored [`Window`]
        id: Id<Window<UserEvent>>,
    },

    /// A [`Window`] gained focus
    WindowGainedFocus {
        /// The ID of the focused [`Window`]
        id: Id<Window<UserEvent>>,
    },

    /// A [`Window`] lost focus
    WindowLostFocus {
        /// The ID of the unfocused [`Window`]
        id: Id<Window<UserEvent>>,
    },

    /// A [`Window`] has been shown
    WindowShown {
        /// The ID of the shown [`Window`]
        id: Id<Window<UserEvent>>,
    },

    /// A [`Window`] has been hidden
    WindowHidden {
        /// The ID of the hidden [`Window`]
        id: Id<Window<UserEvent>>,
    },

    /// A [`Window`]'s content scale changed
    WindowContentScaleChanged {
        /// The ID of the changed [`Window`]
        id: Id<Window<UserEvent>>,

        /// The new content scale of the [`Window`]
        new_content_scale: f32,
    },

    /// A [`Window`] entered fullscreen mode
    WindowEnteredFullscreen {
        /// The ID of the [`Window`] that entered fullscreen mode
        id: Id<Window<UserEvent>>,
    },

    /// A [`Window`] left fullscreen mode
    WindowLeftFullscreen {
        /// The ID of the [`Window`] that left fullscreen mode
        id: Id<Window<UserEvent>>,
    },

    /// A [`Window`] was destroyed
    WindowDestroyed {
        /// The ID of the destroyed [`Window`]
        id: Id<Window<UserEvent>>,
    },

    /**
     *** KEYBOARD EVENTS ***
     **/

    /// A key was pressed
    KeyDown {
        /// The ID of the [`Window`] that received the key event, if any
        window_id: Option<Id<Window<UserEvent>>>,

        /// The state of the modifier keys when the key was pressed
        key_mod: KeyMod,

        /// The key that was pressed
        key_code: KeyCode,

        /// The raw scan code of the key that was pressed
        scan_code: u32,

        /// Whether this is a repeat event (i.e. the key is being held down)
        is_repeat: bool,
    },

    /// A key was released
    KeyUp {
        /// The ID of the [`Window`] that received the key event, if any
        window_id: Option<Id<Window<UserEvent>>>,

        /// The state of the modifier keys when the key was pressed
        key_mod: KeyMod,

        /// The key that was released
        key_code: KeyCode,

        /// The raw scan code of the key that was released
        scan_code: u32,
    },

    /**
     *** MOUSE EVENTS ***
     **/

    /// The mouse was moved
    MouseMove {
        /// The ID of the [`Window`] that received the key event, if any
        window_id: Option<Id<Window<UserEvent>>>,

        /// The new position of the mouse cursor within the window
        position: Vector2i,
    },

    /// A mouse button was pressed
    MouseButtonDown {
        /// The ID of the [`Window`] that received the key event, if any
        window_id: Option<Id<Window<UserEvent>>>,

        /// The position of the mouse cursor within the window
        position: Vector2i,

        /// The mouse button that was pressed
        button: MouseButton,
    },

    /// A mouse button was released
    MouseButtonUp {
        /// The ID of the [`Window`] that received the key event, if any
        window_id: Option<Id<Window<UserEvent>>>,

        /// The position of the mouse cursor within the window
        position: Vector2i,

        /// The mouse button that was released
        button: MouseButton,
    },

    /// The mouse wheel was scrolled
    MouseWheel {
        /// The ID of the [`Window`] that received the key event, if any
        window_id: Option<Id<Window<UserEvent>>>,

        /// The position of the mouse cursor within the window
        position: Vector2i,

        /// The amount the mouse wheel was scrolled
        delta: i32,
    },

    /**
     *** USER EVENT ***
     **/

    /// An event defined by the user of Alexandria
    User(UserEvent),
}
