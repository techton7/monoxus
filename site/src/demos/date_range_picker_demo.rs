use dioxus::prelude::*;
use dioxus_icons::lucide::{ChevronDown, ChevronLeft, ChevronRight};
use monoxus::date_field::DateFieldSegmentItem;
use monoxus::date_range_field::RangeFieldInputKind;
use monoxus::foundation::date_time::{CalendarDate, DateValue, DateValueRange};
use monoxus::range_calendar::RangeCalendarSnapshot;
use monoxus::DateRangePicker;

const SEG_CLASS: &str = "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent";
const NAV_BTN_CLASS: &str = "inline-flex h-8 w-8 items-center justify-center rounded-button border border-border-input bg-background text-sm text-foreground transition-colors hover:bg-muted data-[disabled]:opacity-40";

#[component]
pub fn DateRangePickerDemo() -> Element {
    let start = DateValue::Date(CalendarDate::from_ymd_clamped(2026, 5, 10));
    let end = DateValue::Date(CalendarDate::from_ymd_clamped(2026, 5, 16));

    rsx! {
        DateRangePicker::Root {
            default_value: DateValueRange::new(Some(start), Some(end)),
            class: "flex flex-col gap-1.5",

            DateRangePicker::Label {
                class: "text-xs font-medium text-foreground-alt select-none",
                "Booking dates"
            }

            div { class: "inline-flex h-10 items-center gap-1 rounded-input border border-border-input bg-background pl-3 pr-1.5 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus",
                DateRangePicker::Input {
                    kind: RangeFieldInputKind::Start,
                    class: "inline-flex items-center",
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DateRangePicker::Segment { key: "s-{seg.index}", part: seg.kind(), index: Some(seg.index), class: SEG_CLASS }
                        }
                    }
                }
                span { class: "px-0.5 text-muted-foreground select-none", "–" }
                DateRangePicker::Input {
                    kind: RangeFieldInputKind::End,
                    class: "inline-flex items-center",
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DateRangePicker::Segment { key: "e-{seg.index}", part: seg.kind(), index: Some(seg.index), class: SEG_CLASS }
                        }
                    }
                }
                DateRangePicker::Trigger {
                    class: "ml-1 inline-flex h-7 w-7 items-center justify-center rounded-button text-xs text-muted-foreground transition-colors hover:bg-muted hover:text-foreground focus:outline-none focus-visible:ring-2 focus-visible:ring-foreground",
                    ChevronDown { class: "h-4 w-4", "aria-hidden": "true" }
                }
            }

            DateRangePicker::Portal {
                DateRangePicker::Content {
                    side_offset: 6.0,
                    class: "z-50 w-72 rounded-card-sm border border-border-card bg-background p-3.5 shadow-popover outline-none origin-(--monoxus-popover-content-transform-origin) transition-[scale,opacity] duration-150 ease-out data-[starting-style]:scale-95 data-[starting-style]:opacity-0 data-[ending-style]:scale-95 data-[ending-style]:opacity-0",

                    DateRangePicker::Calendar {
                        render_children: move |snap: RangeCalendarSnapshot| rsx! {
                            DateRangePicker::Header {
                                class: "mb-3 flex items-center justify-between gap-2",
                                DateRangePicker::PrevButton { class: NAV_BTN_CLASS, ChevronLeft { class: "h-4 w-4", "aria-hidden": "true" } }
                                DateRangePicker::Heading { class: "text-sm font-medium text-foreground" }
                                DateRangePicker::NextButton { class: NAV_BTN_CLASS, ChevronRight { class: "h-4 w-4", "aria-hidden": "true" } }
                            }

                            for (month_idx, month) in snap.months.iter().enumerate() {
                                DateRangePicker::Grid {
                                    key: "{month_idx}",
                                    month_idx: Some(month_idx),
                                    class: "w-full border-collapse select-none",
                                    DateRangePicker::GridHead {
                                        DateRangePicker::GridRow {
                                            class: "grid grid-cols-7 mb-1",
                                            for (i, weekday) in snap.weekdays.iter().enumerate() {
                                                DateRangePicker::HeadCell {
                                                    key: "{i}",
                                                    class: "py-1 text-center text-xs font-medium text-muted-foreground",
                                                    "{weekday}"
                                                }
                                            }
                                        }
                                    }
                                    DateRangePicker::GridBody {
                                        for (w_idx, week) in month.weeks.iter().enumerate() {
                                            DateRangePicker::GridRow {
                                                key: "{w_idx}",
                                                class: "grid grid-cols-7 mt-1",
                                                for date in week {
                                                    DateRangePicker::Cell {
                                                        key: "{date}",
                                                        date: *date,
                                                        month: month.value,
                                                        class: "p-0 m-0 text-center",
                                                        DateRangePicker::Day {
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
        }
    }
}
