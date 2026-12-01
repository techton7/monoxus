use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronLeft, ChevronRight, Ellipsis};
use monoxus::pagination::{PageData, PageItem, PaginationSnapshot};
use monoxus::Pagination;

const NAV_BTN_CLASS: &str = "inline-flex h-9 w-9 items-center justify-center rounded-button border border-border-input bg-background text-foreground shadow-mini transition-colors hover:bg-muted disabled:pointer-events-none disabled:opacity-40";
const PAGE_BTN_CLASS: &str = "inline-flex h-9 w-9 items-center justify-center rounded-button border border-border-input bg-background text-xs font-medium text-foreground shadow-mini transition-colors hover:bg-muted data-[selected]:border-dark data-[selected]:bg-dark data-[selected]:text-background";

#[component]
pub fn PaginationDemo() -> Element {
    let mut page = use_signal(|| 3usize);

    rsx! {
        Pagination::Root {
            count: 100,
            per_page: 10,
            sibling_count: 1,
            page: Some(page()),
            on_page_change: move |next| page.set(next),
            class: "flex items-center gap-1.5",
            render_children: move |snap: PaginationSnapshot| rsx! {
                Pagination::PrevButton {
                    class: NAV_BTN_CLASS,
                    aria_label: "Previous page",
                    ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
                }

                for item in snap.pages {
                    match item {
                        PageItem::Page { value, key } => rsx! {
                            Pagination::Page {
                                key: "{key}",
                                page: PageData::new(value),
                                class: PAGE_BTN_CLASS,
                            }
                        },
                        PageItem::Ellipsis { key } => rsx! {
                            span {
                                key: "{key}",
                                class: "inline-flex h-9 w-7 items-center justify-center text-xs text-muted-foreground select-none",
                                Ellipsis { class: "h-4 w-4", "aria-hidden": "true" }
                            }
                        },
                    }
                }

                Pagination::NextButton {
                    class: NAV_BTN_CLASS,
                    aria_label: "Next page",
                    ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
                }
            },
        }
    }
}
