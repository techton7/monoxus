use dioxus::prelude::*;
use monoxus::foundation::date_time::{CalendarTime, TimeValue};
use monoxus::time_field::TimeFieldSegmentItem;
use monoxus::TimeField;

#[component]
pub fn TimeFieldDemo() -> Element {
    let initial = TimeValue::Time(CalendarTime { hour: 9, minute: 30, second: 0, millisecond: 0 });
    let mut value = use_signal(|| Some(initial));

    rsx! {
        TimeField::Root {
            value: Some(value()),
            on_value_change: move |next: Option<TimeValue>| value.set(next),

            div { class: "flex flex-col gap-1.5",
                TimeField::Label {
                    class: "text-xs font-medium text-foreground-alt select-none",
                    "Daily standup"
                }
                TimeField::Input {
                    class: "inline-flex h-10 items-center rounded-input border border-border-input bg-background px-3 text-sm text-foreground shadow-mini transition-colors hover:border-border-input-hover focus-within:border-border-input-hover focus-within:shadow-date-field-focus",
                    render_children: move |segments: Vec<TimeFieldSegmentItem>| rsx! {
                        for seg in segments {
                            TimeField::Segment {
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
