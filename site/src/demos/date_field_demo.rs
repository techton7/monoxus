use dioxus::prelude::*;
use monoxus::date_field::DateFieldSegmentItem;
use monoxus::foundation::date_time::{CalendarDate, DateValue};
use monoxus::DateField;

#[component]
pub fn DateFieldDemo() -> Element {
    let initial = DateValue::Date(CalendarDate::from_ymd_clamped(2026, 5, 14));

    rsx! {
        DateField::Root {
            default_value: initial,
            div { class: "flex flex-col gap-1.5",
                DateField::Label {
                    class: "text-xs font-medium text-foreground-alt select-none",
                    "Release date"
                }
                DateField::Input {
                    class: "inline-flex h-10 items-center rounded-input border border-border-input bg-background px-3 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus data-[invalid]:border-destructive",
                    render_children: move |segments: Vec<DateFieldSegmentItem>| rsx! {
                        for seg in segments {
                            DateField::Segment {
                                key: "{seg.index}",
                                part: seg.kind(),
                                index: Some(seg.index),
                                class: "rounded px-0.5 py-0.5 tabular-nums outline-none hover:bg-muted focus:bg-dark focus:text-background data-[placeholder]:text-muted-foreground data-[segment=literal]:px-0.5 data-[segment=literal]:text-muted-foreground data-[segment=literal]:hover:bg-transparent",
                            }
                        }
                    }
                }
            }
        }
    }
}
