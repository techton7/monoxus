use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronLeft, ChevronRight};
use monoxus::foundation::date_time::{CalendarDate, DateRange};
use monoxus::range_calendar::RangeCalendarSnapshot;
use monoxus::RangeCalendar;

const NAV_BTN_CLASS: &str = "inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-input bg-background text-sm text-foreground transition-colors hover:bg-muted data-[disabled]:opacity-40";

#[component]
pub fn RangeCalendarDemo() -> Element {
    let start = CalendarDate::from_ymd_clamped(2026, 5, 10);
    let end = CalendarDate::from_ymd_clamped(2026, 5, 16);
    let mut range = use_signal(|| DateRange::new(Some(start), Some(end)));

    rsx! {
        RangeCalendar::Root {
            value: Some(range()),
            default_placeholder: start,
            on_value_change: move |next: DateRange| range.set(next),
            class: "w-72 rounded-card-sm border border-border-card bg-background p-3.5 shadow-mini",
            render_children: move |snap: RangeCalendarSnapshot| rsx! {
                RangeCalendar::Header {
                    class: "mb-3 flex items-center justify-between gap-2",
                    RangeCalendar::PrevButton {
                        class: NAV_BTN_CLASS,
                        ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" }
                    }
                    RangeCalendar::Heading { class: "text-sm font-medium text-foreground" }
                    RangeCalendar::NextButton {
                        class: NAV_BTN_CLASS,
                        ChevronRight { class: "h-4 w-4", "aria-hidden": "true" }
                    }
                }

                for (month_idx, month) in snap.months.iter().enumerate() {
                    RangeCalendar::Grid {
                        key: "{month_idx}",
                        month_idx: Some(month_idx),
                        class: "w-full border-collapse select-none",
                        RangeCalendar::GridHead {
                            RangeCalendar::GridRow {
                                class: "grid grid-cols-7 mb-1",
                                for (i, weekday) in snap.weekdays.iter().enumerate() {
                                    RangeCalendar::HeadCell {
                                        key: "{i}",
                                        class: "py-1 text-center text-xs font-medium text-muted-foreground",
                                        "{weekday}"
                                    }
                                }
                            }
                        }
                        RangeCalendar::GridBody {
                            for (w_idx, week) in month.weeks.iter().enumerate() {
                                RangeCalendar::GridRow {
                                    key: "{w_idx}",
                                    class: "grid grid-cols-7 mt-1",
                                    for date in week {
                                        RangeCalendar::Cell {
                                            key: "{date}",
                                            date: *date,
                                            month: month.value,
                                            class: "p-0 m-0 text-center",
                                            RangeCalendar::Day {
                                                class: "inline-flex h-9 w-full cursor-pointer items-center justify-center rounded-button text-xs font-medium text-foreground outline-none transition-colors hover:bg-muted focus-visible:ring-2 focus-visible:ring-foreground data-[outside-month]:text-muted-foreground/40 data-[today]:border data-[today]:border-border-input data-[highlighted]:rounded-none data-[highlighted]:bg-muted data-[range-middle]:rounded-none data-[range-middle]:bg-muted data-[selection-start]:rounded-button data-[selection-start]:bg-dark data-[selection-start]:text-background data-[selection-end]:rounded-button data-[selection-end]:bg-dark data-[selection-end]:text-background data-[disabled]:pointer-events-none data-[disabled]:opacity-35",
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
