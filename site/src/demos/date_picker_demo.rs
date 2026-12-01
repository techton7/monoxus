use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronDown, ChevronLeft, ChevronRight};
use monoxus::calendar::CalendarSnapshot;
use monoxus::date_field::DateFieldSegmentItem;
use monoxus::foundation::date_time::{CalendarDate, DateValue};
use monoxus::DatePicker;

const NAV_BTN_CLASS: &str = "inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-input bg-background text-sm text-foreground transition-colors hover:bg-muted data-[disabled]:opacity-40";

#[component]
pub fn DatePickerDemo() -> Element {
    let initial = DateValue::Date(CalendarDate::from_ymd_clamped(2026, 5, 14));

    rsx! {
        DatePicker::Root {
            default_value: initial,

            div { class: "flex flex-col gap-1.5",
                DatePicker::Label {
                    class: "text-xs font-medium text-foreground-alt select-none",
                    "Launch date"
                }

                div { class: "inline-flex h-10 items-center gap-1 rounded-input border border-border-input bg-background pl-3 pr-1.5 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus",
                    DatePicker::Input {
                        class: "inline-flex items-center",
                        render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                            for seg in segments {
                                DatePicker::Segment {
                                    key: "{seg.index}",
                                    part: seg.kind(),
                                    index: Some(seg.index),
                                    class: "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:px-0.5 data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent",
                                }
                            }
                        }
                    }
                    DatePicker::Trigger {
                        class: "ml-1 inline-flex h-7 w-7 items-center justify-center rounded-button text-xs text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus:outline-none focus-visible:ring-2 focus-visible:ring-foreground",
                        ChevronDown { class: "h-4 w-4", "aria-hidden": "true" }
                    }
                }
            }

            DatePicker::Portal {
                DatePicker::Content {
                    side_offset: 6.0,
                    class: "z-50 w-72 rounded-card-sm border border-border-card bg-background p-3.5 shadow-popover outline-none origin-(--monoxus-popover-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",

                    DatePicker::Calendar {
                        render_children: move |snap: CalendarSnapshot| rsx! {
                            DatePicker::Header {
                                class: "mb-3 flex items-center justify-between gap-2",
                                DatePicker::PrevButton { class: NAV_BTN_CLASS, ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" } }
                                DatePicker::Heading { class: "text-sm font-medium text-foreground" }
                                DatePicker::NextButton { class: NAV_BTN_CLASS, ChevronRight { class: "h-4 w-4", "aria-hidden": "true" } }
                            }

                            for (month_idx, month) in snap.months.iter().enumerate() {
                                DatePicker::Grid {
                                    key: "{month_idx}",
                                    month_idx: Some(month_idx),
                                    class: "w-full border-collapse select-none",
                                    DatePicker::GridHead {
                                        DatePicker::GridRow {
                                            class: "grid grid-cols-7 mb-1",
                                            for (i, weekday) in snap.weekdays.iter().enumerate() {
                                                DatePicker::HeadCell {
                                                    key: "{i}",
                                                    class: "py-1 text-center text-xs font-medium text-muted-foreground",
                                                    "{weekday}"
                                                }
                                            }
                                        }
                                    }
                                    DatePicker::GridBody {
                                        for (w_idx, week) in month.weeks.iter().enumerate() {
                                            DatePicker::GridRow {
                                                key: "{w_idx}",
                                                class: "grid grid-cols-7",
                                                for date in week {
                                                    DatePicker::Cell {
                                                        key: "{date}",
                                                        date: *date,
                                                        month: month.value,
                                                        class: "p-0.5 text-center",
                                                        DatePicker::Day {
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
        }
    }
}
