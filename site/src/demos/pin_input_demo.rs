use dioxus::prelude::*;
use monoxus::pin_input::PinInputPattern;
use monoxus::PinInput;

#[component]
pub fn PinInputDemo() -> Element {
    rsx! {
        PinInput::Root {
            max_length: 6,
            pattern: PinInputPattern::Digits,
            aria_label: "One-time verification code",
            class: "inline-flex items-center gap-2",

            for index in 0..6 {
                PinInput::Cell {
                    key: "{index}",
                    index,
                    class: "flex h-11 w-10 items-center justify-center rounded-input border border-border-input bg-background-alt text-base font-semibold text-foreground shadow-mini transition-colors data-[active]:border-foreground data-[active]:ring-2 data-[active]:ring-foreground/20",
                }
            }
        }
    }
}
