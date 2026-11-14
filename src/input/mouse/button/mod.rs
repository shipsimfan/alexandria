mod display;

/// A button on the mouse
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MouseButton {
    /// The left mouse button
    Left,

    /// The right mouse button
    Right,

    /// The middle mouse button (usually the scroll wheel)
    Middle,

    /// Any other mouse button not covered by the standard buttons
    Other(u8),
}
