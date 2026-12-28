use leptos::prelude::*;

use crate::data::home;
use crate::utils::doc_metrics;

#[component]
pub fn MaskedBanner() -> impl IntoView {
    let data = home();
    let text = data.masked_heading.clone();
    let scroll = expect_context::<RwSignal<f64>>();
    let viewport = expect_context::<RwSignal<(f64, f64)>>();

    let (first_line, second_line) = match text.split_once("impact of") {
        Some((before, after)) => (
            format!("{}impact of", before),
            after.trim().to_string(),
        ),
        None => (text.clone(), String::new()),
    };

    let reveal = Memo::new(move |_| {
        let vh = viewport.get().1;
        let top = doc_metrics("masked-heading").0;
        let screen_top = top - scroll.get();
        ((vh * 0.62 - screen_top) / (vh * 0.45)).clamp(0.0, 1.0)
    });
    let reveal_style = move || {
        let r = reveal.get();
        if r >= 0.999 {
            "clip-path: none;".to_string()
        } else {
            format!("clip-path: inset(0 {:.2}% 0 0);", (1.0 - r) * 100.0)
        }
    };

    view! {
        <section id="masked" class="masked-section">
            <div class="container">
                <div id="masked-heading" class="masked-layout">
                    <h2 class="masked-title masked-base">
                        <span class="masked-line">{first_line.clone()}</span>
                        {" "}
                        <span class="masked-line">{second_line.clone()}</span>
                    </h2>
                    <h2 class="masked-title masked-reveal" aria-hidden="true" style=reveal_style>
                        <span class="masked-line">{first_line}</span>
                        {" "}
                        <span class="masked-line">{second_line}</span>
                    </h2>
                </div>
            </div>
        </section>
    }
}
