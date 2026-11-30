/// Registry of concise Rust type definitions displayed inside the API Reference
/// `Type` column popover for recurring complex enum and struct types.

const TYPE_DEFINITIONS: &[(&str, &str)] = &[
    (
        "ChangeEvent",
        "pub struct ChangeEvent<T> {\n    pub fn value(&self) -> &T;\n    pub fn into_value(self) -> T;\n    pub fn reason(&self) -> ChangeReason;\n    pub fn source(&self) -> ChangeSource;\n    pub fn cancel(&self);\n    pub fn is_canceled(&self) -> bool;\n    pub fn allow_propagation(&self);\n    pub fn is_dismissal(&self) -> bool;\n}",
    ),
    (
        "DismissBehavior",
        "pub enum DismissBehavior {\n    Close, // default\n    DeferOtherwiseClose,\n    DeferOtherwiseIgnore,\n    Ignore,\n}",
    ),
    (
        "PlacementSide",
        "pub enum PlacementSide {\n    Top,\n    Right,\n    Bottom, // default\n    Left,\n}",
    ),
    (
        "PlacementAlign",
        "pub enum PlacementAlign {\n    Start,\n    Center, // default\n    End,\n}",
    ),
    (
        "StickyStrategy",
        "pub enum StickyStrategy {\n    Partial, // default\n    Always,\n}",
    ),
    (
        "FloatingContentChildProps",
        "pub struct FloatingContentChildProps {\n    pub wrapper_props: Vec<Attribute>,\n    pub props: Vec<Attribute>,\n}",
    ),
    (
        "ChildProps",
        "pub struct ChildProps<S = ()> {\n    pub props: Vec<Attribute>,\n    pub state: S,\n}",
    ),
    (
        "TransitionStatus",
        "pub enum TransitionStatus {\n    None, // default\n    Starting,\n    Idle,\n    Ending,\n}",
    ),
    (
        "DialogMode",
        "pub enum DialogMode {\n    Modal, // default\n    NonModal,\n}",
    ),
    (
        "PortalHost",
        "pub enum PortalHost {\n    Default,\n    Inline,\n    Named(Cow<'static, str>),\n}",
    ),
    (
        "ButtonType",
        "pub enum ButtonType {\n    Button, // default\n    Submit,\n    Reset,\n}",
    ),
    (
        "AsyncButtonAction",
        "pub struct AsyncButtonAction { /* Rc<dyn Fn(MouseEvent) -> Pin<Box<dyn Future<Output = ()>>>> */ }\n\nimpl AsyncButtonAction {\n    pub fn new<F, Fut>(handler: F) -> Self;\n}",
    ),
    (
        "CheckedState",
        "pub enum CheckedState {\n    Checked,\n    Unchecked, // default\n    Indeterminate,\n}",
    ),
    (
        "Direction",
        "pub enum Direction {\n    Ltr, // default\n    Rtl,\n}",
    ),
    (
        "Orientation",
        "pub enum Orientation {\n    Horizontal, // default\n    Vertical,\n    Both,\n}",
    ),
    (
        "ScrollAreaType",
        "pub enum ScrollAreaType {\n    Hover, // default\n    Scroll,\n    Auto,\n    Always,\n}",
    ),
    (
        "TabsActivationMode",
        "pub enum TabsActivationMode {\n    Automatic, // default\n    Manual,\n}",
    ),
    (
        "ToastPosition",
        "pub enum ToastPosition {\n    TopLeft,\n    TopCenter,\n    TopRight,\n    BottomLeft,\n    BottomCenter,\n    BottomRight, // default\n}",
    ),
    (
        "SwipeDirection",
        "pub enum SwipeDirection {\n    Top,\n    Right,\n    Bottom,\n    Left,\n}",
    ),
    (
        "CalendarDate",
        "pub struct CalendarDate {\n    pub year: i32,\n    pub month: u8,\n    pub day: u8,\n}",
    ),
    (
        "DateValue",
        "pub enum DateValue {\n    Date(CalendarDate),\n    DateTime(CalendarDateTime),\n}",
    ),
    (
        "DateRange",
        "pub type DateRange = ChronoRange<CalendarDate>;\n\npub struct ChronoRange<T> {\n    pub start: Option<T>,\n    pub end: Option<T>,\n}",
    ),
    (
        "DateValueRange",
        "pub type DateValueRange = ChronoRange<DateValue>;\n\npub struct ChronoRange<T> {\n    pub start: Option<T>,\n    pub end: Option<T>,\n}",
    ),
    (
        "TimeValue",
        "pub enum TimeValue {\n    Time(CalendarTime),\n    DateTime(CalendarDateTime),\n}",
    ),
    (
        "TimeRange",
        "pub type TimeRange = ChronoRange<TimeValue>;\n\npub struct ChronoRange<T> {\n    pub start: Option<T>,\n    pub end: Option<T>,\n}",
    ),
    (
        "Granularity",
        "pub enum Granularity {\n    Day, // default\n    Hour,\n    Minute,\n    Second,\n}",
    ),
    (
        "HourCycle",
        "pub enum HourCycle {\n    H12, // default\n    H24,\n}",
    ),
    (
        "Weekday",
        "pub enum Weekday {\n    Sunday = 0, // default\n    Monday = 1,\n    Tuesday = 2,\n    Wednesday = 3,\n    Thursday = 4,\n    Friday = 5,\n    Saturday = 6,\n}",
    ),
    (
        "SelectionMode",
        "pub enum SelectionMode {\n    Single, // default\n    Multiple,\n}",
    ),
    (
        "AccordionMode",
        "pub enum AccordionMode {\n    Single { collapsible: bool }, // default: false\n    Multiple,\n}",
    ),
    (
        "ToggleGroupMode",
        "pub enum ToggleGroupMode {\n    Single, // default\n    Multiple,\n}",
    ),
];

fn lookup_exact(name: &str) -> Option<&'static str> {
    TYPE_DEFINITIONS
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, def)| *def)
}

fn strip_wrapper<'a>(mut ty: &'a str) -> &'a str {
    const WRAPPERS: &[&str] = &["Option", "EventHandler", "Callback", "Vec"];

    loop {
        let trimmed = ty.trim();
        let mut stripped = false;
        for wrapper in WRAPPERS {
            if let Some(rest) = trimmed.strip_prefix(wrapper) {
                if let Some(inner) = rest.strip_prefix('<').and_then(|s| s.strip_suffix('>')) {
                    ty = inner.trim();
                    stripped = true;
                    break;
                }
            }
        }
        if !stripped {
            return trimmed;
        }
    }
}

fn extract_head_ident(ty: &str) -> &str {
    let base = ty.split('<').next().unwrap_or(ty);
    let base = base.split(',').next().unwrap_or(base).trim();
    base.rsplit("::").next().unwrap_or(base).trim()
}

fn lookup_in_type_expr(ty: &str) -> Option<&'static str> {
    let unwrapped = strip_wrapper(ty);
    if let Some(def) = lookup_exact(extract_head_ident(unwrapped)) {
        return Some(def);
    }

    for token in ty.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        if token.is_empty() {
            continue;
        }
        if let Some(def) = lookup_exact(token) {
            return Some(def);
        }
    }

    None
}

/// Returns a concise Rust definition for a recurring complex type referenced by
/// `type_simple` or `type_full`, stripping common wrappers (`Option<...>`,
/// `EventHandler<...>`, `Callback<...>`, `Vec<...>`) and falling back to exact
/// identifier token matching.
pub fn lookup_type_definition(type_simple: &str, type_full: &str) -> Option<&'static str> {
    lookup_in_type_expr(type_simple).or_else(|| lookup_in_type_expr(type_full))
}
