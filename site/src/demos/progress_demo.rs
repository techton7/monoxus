use dioxus::prelude::*;
use monoxus::Progress;
use std::time::Duration;

#[component]
pub fn ProgressDemo() -> Element {
    let mut progress = use_signal(|| 20.0_f64);

    use_effect(move || {
        spawn(async move {
            loop {
                futures_timer::Delay::new(Duration::from_millis(900)).await;
                let Ok(mut val) = progress.try_write() else {
                    break;
                };
                *val = if *val >= 100.0 { 20.0 } else { *val + 20.0 };
            }
        });
    });

    let pct = progress();

    rsx! {
        div { class: "flex w-full max-w-sm flex-col gap-2.5",
            div { class: "flex items-center justify-between text-xs",
                span { class: "font-medium text-foreground", "Building WASM bundle" }
                span { class: "text-muted-foreground", "{pct:.0}%" }
            }

            Progress::Root {
                value: Some(pct),
                class: "h-2.5 w-full overflow-hidden rounded-full bg-muted",
                Progress::Indicator {
                    class: "h-full rounded-full bg-dark transition-all duration-300",
                    style: "width: {pct}%",
                }
            }
        }
    }
}
