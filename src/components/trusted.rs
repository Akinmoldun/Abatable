use leptos::prelude::*;

use crate::data::home;
use crate::utils::{doc_metrics, every};

#[component]
pub fn TrustedSection() -> impl IntoView {
    let data = home();
    let trusted = &data.trusted;
    let scroll = expect_context::<RwSignal<f64>>();
    let viewport = expect_context::<RwSignal<(f64, f64)>>();
    let show_alt = RwSignal::new(false);

    // Swap between the two supplied logo sets, like the original grid.
    every(3200, move || show_alt.update(|value| *value = !*value));

    // Split the heading into words/chars so the scroll reveal can colour each char.
    let mut char_index = 0usize;
    let heading_words: Vec<Vec<(usize, String)>> = trusted
        .heading
        .split(' ')
        .map(|word| {
            word.chars()
                .map(|ch| {
                    let index = char_index;
                    char_index += 1;
                    (index, ch.to_string())
                })
                .collect()
        })
        .collect();
    let total_chars = char_index.max(1);
    let heading = trusted.heading.clone();

    let reveal = Memo::new(move |_| {
        let vh = viewport.get().1;
        let heading_top = doc_metrics("trusted-heading").0;
        let screen_top = heading_top - scroll.get();
        ((vh * 0.98 - screen_top) / (vh * 0.48)).clamp(0.0, 1.0)
    });
    let char_style = move |index: usize| -> String {
        let fraction = index as f64 / (total_chars.saturating_sub(1).max(1)) as f64;
        let alpha = 0.2 + 0.8 * ((reveal.get() * 1.14 - fraction * 0.96) / 0.13).clamp(0.0, 1.0);
        format!("color: rgba(10,10,10,{:.3});", alpha)
    };

    view! {
        <section id="trusted" class="trusted-section">
            <div class="container trusted-contain">
                <div class="trusted-header">
                    <h2 id="trusted-heading" class="trusted-heading" aria-label=heading>
                        {heading_words
                            .iter()
                            .map(|word| {
                                view! {
                                    <span class="tw-word" aria-hidden="true">
                                        {word
                                            .iter()
                                            .map(|(index, ch)| {
                                                let index = *index;
                                                view! {
                                                    <span class="tw-char" style=move || char_style(index)>
                                                        {ch.clone()}
                                                    </span>
                                                }
                                            })
                                            .collect_view()}
                                    </span>
                                }
                            })
                            .collect_view()}
                    </h2>
                </div>

                <div class="trusted-grid-wrap">
                    <div
                        class=move || {
                            format!("trusted-grid {}", if show_alt.get() { "show-alt" } else { "" })
                        }
                    >
                        {trusted
                            .partners
                            .iter()
                            .map(|partner| {
                                view! {
                                    <div class="trusted-cell">
                                        <img
                                            class="trusted-logo trusted-logo--base"
                                            src=partner.logo.clone()
                                            alt=partner.name.clone()
                                            loading="lazy"
                                        />
                                        <img
                                            class="trusted-logo trusted-logo--alt"
                                            src=partner.alt_logo.clone()
                                            alt=partner.alt_name.clone()
                                            loading="lazy"
                                        />
                                    </div>
                                }
                            })
                            .collect_view()}
                    </div>
                    <span class="t-corner t-corner--tl" aria-hidden="true"></span>
                    <span class="t-corner t-corner--tr" aria-hidden="true"></span>
                    <span class="t-corner t-corner--bl" aria-hidden="true"></span>
                    <span class="t-corner t-corner--br" aria-hidden="true"></span>
                </div>
            </div>
        </section>
    }
}
