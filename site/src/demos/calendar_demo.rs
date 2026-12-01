use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronLeft, ChevronRight};
use monoxus::calendar::CalendarSnapshot;
use monoxus::foundation::date_time::CalendarDate;
use monoxus::Calendar;

const NAV_BTN_CLASS: &str = "inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-input bg-background text-sm text-foreground transition-colors hover:bg-muted data-[disabled]:opacity-40";

#[component]
pub fn CalendarDemo() -> Element {
    let initial = CalendarDate::from_ymd_clamped(2026, 5, 14);

    rsx! {
        Calendar::Root {
            default_value: initial,
            default_placeholder: initial,
            class: "w-72 rounded-card-sm border border-border-card bg-background p-3.5 shadow-mini",
            render_children: move |snap: CalendarSnapshot| rsx! {
                Calendar::Header {
                    class: "mb-3 flex items-center justify-between gap-2",
                    Calendar::PrevButton { class: NAV_BTN_CLASS, ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" } }
                    Calendar::Heading { class: "text-sm font-medium text-foreground" }
                    Calendar::NextButton { class: NAV_BTN_CLASS, ChevronRight { class: "h-4 w-4", "aria-hidden": "true" } }
                }

                for (month_idx, month) in snap.months.iter().enumerate() {
                    Calendar::Grid {
                        key: "{month_idx}",
                        month_idx: Some(month_idx),
                        class: "w-full border-collapse select-none",
                        Calendar::GridHead {
                            Calendar::GridRow {
                                class: "grid grid-cols-7 mb-1",
                                for (i, weekday) in snap.weekdays.iter().enumerate() {
                                    Calendar::HeadCell {
                                        key: "{i}",
                                        class: "py-1 text-center text-xs font-medium text-muted-foreground",
                                        "{weekday}"
                                    }
                                }
                            }
                        }
                        Calendar::GridBody {
                            for (w_idx, week) in month.weeks.iter().enumerate() {
                                Calendar::GridRow {
                                    key: "{w_idx}",
                                    class: "grid grid-cols-7",
                                    for date in week {
                                        Calendar::Cell {
                                            key: "{date}",
                                            date: *date,
                                            month: month.value,
                                            class: "p-0.5 text-center",
                                            Calendar::Day {
                                                class: "inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-button text-xs font-medium text-foreground outline-none transition-colors hover:bg-muted focus-visible:ring-2 focus-visible:ring-foreground data-[outside-month]:text-muted-foreground/40 data-[today]:border data-[today]:border-border-input data-[selected]:bg-dark data-[selected]:text-background data-[disabled]:pointer-events-none data-[disabled]:opacity-35",
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
