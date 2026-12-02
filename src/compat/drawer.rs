//! `[KEEP-MONOXUS-BRAND]` Vaul-compatible attribute and CSS variable projections for `Drawer`.
//!
//! Vendored shadcn `style-*.css` rules target `[data-vaul-drawer-direction=...]`
//! selectors and `--nested-drawers` custom properties. Keeping these projections
//! in `monoxus::compat` preserves full CSS compatibility without leaking brand
//! strings into `ui-sdk`.

use dioxus::prelude::Attribute;
use ui_sdk::drawer::DrawerDirection;

/// Brand-compat attribute name matched by vendored shadcn drawer stylesheets.
pub const VAUL_DRAWER_DIRECTION_ATTR: &str = "data-vaul-drawer-direction";

/// Brand-compat CSS custom property tracking nested open drawers.
pub const NESTED_DRAWERS_CSS_VAR: &str = "--nested-drawers";

/// Projects a [`DrawerDirection`] onto its `data-vaul-drawer-direction` string value.
pub const fn vaul_drawer_direction_value(direction: DrawerDirection) -> &'static str {
    direction.as_str()
}

/// Builds the `data-vaul-drawer-direction` [`Attribute`] for `direction`.
pub fn vaul_drawer_direction_attr(direction: DrawerDirection) -> Attribute {
    Attribute::new(VAUL_DRAWER_DIRECTION_ATTR, direction.as_str(), None, false)
}

/// Pushes the `data-vaul-drawer-direction` [`Attribute`] into `attrs`.
pub fn push_vaul_drawer_direction_attr(attrs: &mut Vec<Attribute>, direction: DrawerDirection) {
    attrs.push(vaul_drawer_direction_attr(direction));
}

/// Builds the `--nested-drawers: {count};` inline style fragment.
pub fn drawer_nested_style_var(nested_open_count: usize) -> String {
    format!("{NESTED_DRAWERS_CSS_VAR}: {nested_open_count};")
}

/// Pushes the `--nested-drawers: {count};` inline style fragment into `style_parts`.
pub fn push_drawer_nested_var(style_parts: &mut Vec<String>, nested_open_count: usize) {
    style_parts.push(drawer_nested_style_var(nested_open_count));
}
