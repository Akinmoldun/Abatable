use leptos::prelude::*;

use crate::components::icons::{ArrowDown, ArrowUp};
use crate::data::home;
use crate::utils::every;

#[component]
pub fn ResultsSection() -> impl IntoView {
    let data = home();
    let results = &data.results;
    let count = results.stats.len().max(1);
    let (active, set_active) = signal(0usize);

    every(4200, move || {
        set_active.update(|index| *index = (*index + 1) % count);
    });

    let previous = move |_| {
        set_active.update(|index| *index = (*index + count - 1) % count);
    };
    let next = move |_| {
        set_active.update(|index| *index = (*index + 1) % count);
    };

    view! {
        <section id="results" class="results-section">
            <div class="container results-contain">
                <div class="results-layout">
                    <div class="results-intro">
                        <h4 class="results-intro-text">{results.intro.clone()}</h4>
                    </div>

                    <div class="stats-wrap">
                        <div class="stats-viewport">
                            <div
                                class="stats-track"
                                style=move || format!("--active-index: {};", active.get())
                            >
                                {results
                                    .stats
                                    .iter()
                                    .enumerate()
                                    .map(|(index, stat)| {
                                        view! {
                                            <div
                                                class=move || {
                                                    format!(
                                                        "stat-row {}",
                                                        if active.get() == index { "is-active" } else { "" }
                                                    )
                                                }
                                                aria-hidden=move || {
                                                    if active.get() == index { "false" } else { "true" }
                                                }
                                            >
                                                <div class="stat-number">{stat.value.clone()}</div>
                                                <div class="stat-label">{stat.label.clone()}</div>
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>

                        <div class="stats-nav">
                            <button
                                type="button"
                                class="stats-btn"
                                aria-label="Previous statistic"
                                on:click=previous
                            >
                                <ArrowUp />
                            </button>
                            <button
                                type="button"
                                class="stats-btn"
                                aria-label="Next statistic"
                                on:click=next
                            >
                                <ArrowDown />
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </section>
    }
}
