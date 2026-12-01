use dioxus::prelude::*;
use monoxus::date_field::DateFieldSegmentItem;
use monoxus::date_range_field::RangeFieldInputKind;
use monoxus::foundation::date_time::{CalendarDate, DateValue, DateValueRange};
use monoxus::DateRangeField;

const SEG_CLASS: &str = "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent";

#[component]
pub fn DateRangeFieldDemo() -> Element {
    let start = DateValue::Date(CalendarDate::from_ymd_clamped(2026, 5, 10));
    let end = DateValue::Date(CalendarDate::from_ymd_clamped(2026, 5, 16));

    rsx! {
        DateRangeField::Root {
            default_value: DateValueRange::new(Some(start), Some(end)),
            class: "flex flex-col gap-1.5",

            DateRangeField::Label {
                class: "text-xs font-medium text-foreground-alt select-none",
                "Sprint window"
            }

            div { class: "inline-flex h-10 items-center gap-1.5 rounded-input border border-border-input bg-background px-3 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus",
                DateRangeField::Input {
                    kind: RangeFieldInputKind::Start,
                    class: "inline-flex items-center",
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DateRangeField::Segment {
                                key: "s-{seg.index}",
                                part: seg.kind(),
                                index: Some(seg.index),
                                class: SEG_CLASS,
                            }
                        }
                    }
                }
                span { class: "px-1 text-muted-foreground select-none", "–" }
                DateRangeField::Input {
                    kind: RangeFieldInputKind::End,
                    class: "inline-flex items-center",
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DateRangeField::Segment {
                                key: "e-{seg.index}",
                                part: seg.kind(),
                                index: Some(seg.index),
                                class: SEG_CLASS,
                            }
                        }
                    }
                }
            }
        }
    }
}
