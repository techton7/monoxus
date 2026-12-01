use dioxus::prelude::*;
use monoxus::foundation::date_time::{CalendarTime, TimeRange, TimeValue};
use monoxus::time_field::TimeFieldSegmentItem;
use monoxus::time_range_field::RangeFieldInputKind;
use monoxus::TimeRangeField;

const SEGMENT_CLASS: &str = "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent";

#[component]
pub fn TimeRangeFieldDemo() -> Element {
    let start = TimeValue::Time(CalendarTime { hour: 9, minute: 0, second: 0, millisecond: 0 });
    let end = TimeValue::Time(CalendarTime { hour: 17, minute: 30, second: 0, millisecond: 0 });
    let mut range = use_signal(|| TimeRange::new(Some(start), Some(end)));

    rsx! {
        TimeRangeField::Root {
            value: Some(range()),
            on_value_change: move |next: TimeRange| range.set(next),
            class: "flex flex-col gap-1.5",

            TimeRangeField::Label {
                class: "text-xs font-medium text-foreground-alt select-none",
                "Office hours"
            }

            div { class: "inline-flex h-10 items-center gap-1.5 rounded-input border border-border-input bg-background px-3 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus",
                TimeRangeField::Input {
                    kind: RangeFieldInputKind::Start,
                    class: "inline-flex items-center",
                    render_children: move |segments: Vec<TimeFieldSegmentItem>| rsx! {
                        for seg in segments {
                            TimeRangeField::Segment {
                                key: "s-{seg.index}",
                                part: seg.kind(),
                                index: Some(seg.index),
                                class: SEGMENT_CLASS,
                            }
                        }
                    }
                }

                span { class: "px-1 text-muted-foreground select-none", "–" }

                TimeRangeField::Input {
                    kind: RangeFieldInputKind::End,
                    class: "inline-flex items-center",
                    render_children: move |segments: Vec<TimeFieldSegmentItem>| rsx! {
                        for seg in segments {
                            TimeRangeField::Segment {
                                key: "e-{seg.index}",
                                part: seg.kind(),
                                index: Some(seg.index),
                                class: SEGMENT_CLASS,
                            }
                        }
                    }
                }
            }
        }
    }
}
