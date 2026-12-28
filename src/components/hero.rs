use leptos::prelude::*;

use crate::data::home;
use crate::utils::{doc_metrics, pinned_progress, scroll_to_y, smoothstep};

const WORD_THRESHOLDS: [f64; 10] = [-1.0, -1.0, 0.125, 0.22, 0.32, 0.42, 0.52, 0.62, 0.72, 0.85];

fn word_threshold(index: usize) -> f64 {
    WORD_THRESHOLDS.get(index).copied().unwrap_or(0.9)
}

#[component]
pub fn HeroSection() -> impl IntoView {
    let data = home();
    let hero = &data.hero;
    let scroll = expect_context::<RwSignal<f64>>();
    let viewport = expect_context::<RwSignal<(f64, f64)>>();

    let progress = Memo::new(move |_| pinned_progress("hero", scroll.get(), viewport.get().1));

    let layer2_style = move || {
        let reveal = smoothstep(0.0, 0.38, progress.get());
        if reveal >= 0.999 {
            "clip-path: none;".to_string()
        } else {
            format!("clip-path: circle({:.2}% at 22% 68%);", reveal * 150.0)
        }
    };
    let layer3_style = move || {
        let reveal = smoothstep(0.10, 0.82, progress.get());
        if reveal >= 0.999 {
            "clip-path: none;".to_string()
        } else {
            format!("clip-path: circle({:.2}% at 28% 30%);", reveal * 140.0)
        }
    };
    let map_style = move || {
        format!(
            "transform: translate3d(0, 0, 0) scale({:.4});",
            1.02 + 0.035 * progress.get()
        )
    };
    let side_text_style = move || format!("--hp: {:.3};", progress.get());

    view! {
        <section id="hero" class="hero-section">
            // ------------------------- Desktop pinned hero -------------------------
            <div class="hero-desktop">
                <div class="hero-pin">
                    <div class="hero-map" aria-hidden="true">
                        <div class="hero-map-scale" style=map_style>
                            <img class="hero-map-img" src="/assets/images/bg/light-map.webp" alt="" loading="eager" fetchpriority="high" />
                            <img class="hero-map-layer" src="/assets/images/hero/hero-layer-1.svg" alt="" loading="eager" />
                            <img class="hero-map-layer" src="/assets/images/hero/hero-layer-2.svg" alt="" loading="eager" style=layer2_style />
                            <img class="hero-map-layer" src="/assets/images/hero/hero-layer-3.svg" alt="" loading="eager" style=layer3_style />
                        </div>
                    </div>

                    // Off-white blocks create the L-shaped map windows.
                    <div class="hero-fill-tr" aria-hidden="true"></div>
                    <div class="hero-fill-bl" aria-hidden="true"></div>

                    // Coordinates, crosshair, and the top-right narrative.
                    <div class="hero-lines" aria-hidden="true">
                        <span class="hero-line-h"></span>
                        <span class="hero-line-v"></span>
                        <span class="hero-cross"><i></i><i></i></span>
                    </div>

                    <div class="hero-top">
                        <div class="hero-top-map-space"></div>
                        <div class="hero-side">
                            <ul class="hero-dots" aria-label="Hero sections">
                                {hero
                                    .dots
                                    .iter()
                                    .enumerate()
                                    .map(|(i, dot)| {
                                        let active = move || {
                                            let p = progress.get();
                                            let current = if p < 0.2 {
                                                0
                                            } else if p < 0.62 {
                                                1
                                            } else {
                                                2
                                            };
                                            current == i
                                        };
                                        let label = dot.label.clone();
                                        let target = dot.target.clone();
                                        view! {
                                            <li>
                                                <button
                                                    type="button"
                                                    class=move || {
                                                        format!("hero-dot {}", if active() { "is-active" } else { "" })
                                                    }
                                                    aria-label=format!("Scroll to {}", label)
                                                    data-target=target
                                                    on:click=move |_| {
                                                        let (top, _) = doc_metrics("hero");
                                                        let vh = viewport.get_untracked().1;
                                                        scroll_to_y(top + i as f64 * vh);
                                                    }
                                                >
                                                    <span class="hero-dot-ring"></span>
                                                    <span class="hero-dot-inner"></span>
                                                </button>
                                            </li>
                                        }
                                    })
                                    .collect_view()}
                            </ul>

                            <div class="hero-side-text" style=side_text_style>
                                {hero
                                    .side_lines
                                    .iter()
                                    .enumerate()
                                    .map(|(line_index, line)| {
                                        let offset: usize = hero.side_lines[..line_index]
                                            .iter()
                                            .map(|l| l.split_whitespace().count())
                                            .sum();
                                        view! {
                                            <div class="hero-side-line">
                                                {line
                                                    .split_whitespace()
                                                    .enumerate()
                                                    .map(|(word_index, word)| {
                                                        let wt = word_threshold(offset + word_index);
                                                        let text = format!("{} ", word);
                                                        view! {
                                                            <span
                                                                class="hero-side-word"
                                                                style=format!("--wt: {:.3};", wt)
                                                            >
                                                                {text}
                                                            </span>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    </div>

                    <div class="hero-bottom">
                        <h1 class="hero-h1">
                            {hero
                                .heading_lines
                                .iter()
                                .map(|line| view! { <span class="hero-h1-line">{line.clone()}</span> })
                                .collect_view()}
                        </h1>
                    </div>
                </div>
            </div>

            // ------------------------- Mobile / tablet hero -------------------------
            <div class="hero-mobile">
                <div class="hero-mobile-content">
                    <h1 class="hero-mobile-h1">{hero.heading_lines.join(" ")}</h1>
                    <p class="hero-mobile-copy">
                        {hero
                            .side_lines
                            .iter()
                            .map(|line| {
                                view! { <span class="hero-mobile-copy-line">{line.clone()}</span> }
                            })
                            .collect_view()}
                    </p>
                </div>
                <div class="hero-mobile-map" aria-hidden="true">
                    <div class="hero-mobile-map-inner">
                        <img class="hero-map-img" src="/assets/images/bg/light-map.webp" alt="" />
                        <img class="hero-map-layer" src="/assets/images/hero/hero-layer-1.svg" alt="" />
                        <img class="hero-map-layer hero-m-layer-2" src="/assets/images/hero/hero-layer-2.svg" alt="" />
                        <img class="hero-map-layer hero-m-layer-3" src="/assets/images/hero/hero-layer-3.svg" alt="" />
                    </div>
                    <span class="hero-mobile-rule"></span>
                    <span class="hero-mobile-cross"><i></i><i></i></span>
                </div>
            </div>
        </section>
    }
}
