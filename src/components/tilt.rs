use leptos::prelude::*;

use crate::data::home;
use crate::utils::{ease_out_cubic, lerp, pinned_progress, smoothstep};

const CARD_START: [(f64, f64, f64); 4] = [
    (-300.0, 0.0, -38.0),
    (-110.0, 0.0, -24.0),
    (90.0, 0.0, -8.0),
    (290.0, 0.0, 10.0),
];

const CARD_FINAL: [(f64, f64, f64); 4] = [
    (-205.0, 18.0, -16.0),
    (-85.0, 2.0, -8.0),
    (55.0, -10.0, 4.0),
    (195.0, 14.0, 14.0),
];

fn card_transform(index: usize, progress: f64, vw: f64, vh: f64) -> String {
    let (start_x, _, start_rot) = CARD_START[index.min(3)];
    let (final_x, final_y, final_rot) = CARD_FINAL[index.min(3)];

    let start = 0.08 + 0.185 * index as f64;
    let end = start + 0.28;
    let t = ((progress - start) / (end - start)).clamp(0.0, 1.0);
    let eased = ease_out_cubic(t);

    let scale = (vw / 1440.0).clamp(0.72, 1.25);
    // Start just below the stage so an inactive card is never visible.
    let start_y = vh * 0.62 + 330.0;
    let arc = (eased * std::f64::consts::PI).sin();
    let x = lerp(start_x, final_x, eased) * scale + (index as f64 - 1.5) * 28.0 * arc;
    let y = lerp(start_y, final_y, eased);

    format!(
        "transform: translate(-50%, -50%) translate3d({:.2}px, {:.2}px, 0) rotate({:.2}deg);",
        x,
        y,
        lerp(start_rot, final_rot, eased)
    )
}

#[component]
pub fn TiltSection() -> impl IntoView {
    let data = home();
    let tilt = &data.tilt;
    let scroll = expect_context::<RwSignal<f64>>();
    let viewport = expect_context::<RwSignal<(f64, f64)>>();

    let progress = Memo::new(move |_| pinned_progress("tilt", scroll.get(), viewport.get().1));
    let heading_style = move || {
        let p = progress.get();
        let opacity = 1.0 - smoothstep(0.025, 0.155, p);
        format!(
            "opacity: {:.3}; transform: translate3d(0, calc(-50% - {:.1}px), 0);",
            opacity,
            p * 55.0
        )
    };

    view! {
        <section id="tilt" class="tilt-section">
            <div class="tilt-stage">
                <div class="tilt-bg" aria-hidden="true">
                    <img src="/assets/images/bg/topography-main.svg" alt="" loading="lazy" />
                    <div class="tilt-cross-mark tilt-cross-mark--tl"></div>
                    <div class="tilt-cross-mark tilt-cross-mark--tm"></div>
                    <div class="tilt-cross-mark tilt-cross-mark--tr"></div>
                    <div class="tilt-cross-mark tilt-cross-mark--ml"></div>
                    <div class="tilt-cross-mark tilt-cross-mark--mr"></div>
                    <div class="tilt-cross-mark tilt-cross-mark--bl"></div>
                    <div class="tilt-cross-mark tilt-cross-mark--bm"></div>
                    <div class="tilt-cross-mark tilt-cross-mark--br"></div>
                </div>

                <div class="tilt-heading" style=heading_style>
                    <h2 class="tilt-title">{tilt.heading.clone()}</h2>
                    <p class="tilt-subtitle">{tilt.subtitle.clone()}</p>
                </div>

                <div class="tilt-cards-layer">
                    {tilt
                        .cards
                        .iter()
                        .enumerate()
                        .map(|(index, card)| {
                            let theme = card.theme.clone();
                            view! {
                                <article
                                    class=format!("tilt-card tilt-card--{}", theme)
                                    style=move || {
                                        let (vw, vh) = viewport.get();
                                        format!(
                                            "z-index: {}; {}",
                                            index + 1,
                                            card_transform(index, progress.get(), vw, vh)
                                        )
                                    }
                                >
                                    <img
                                        class="tilt-card-icon"
                                        src=card.icon.clone()
                                        alt=""
                                        loading="lazy"
                                    />
                                    <div class="tilt-card-copy">
                                        <h3 class="tilt-card-title">{card.title.clone()}</h3>
                                        <p class="tilt-card-body">{card.body.clone()}</p>
                                    </div>
                                </article>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}
