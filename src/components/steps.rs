use leptos::prelude::*;

use crate::data::home;
use crate::utils::{doc_metrics, pinned_progress};

/// Poster frame path for a step video. Videos keep their poster next to them.
fn poster_for(video: &str) -> String {
    let file = video.rsplit('/').next().unwrap_or(video);
    let stem = file.trim_end_matches(".mp4");
    format!("/assets/videos/posters/{stem}.jpg")
}

#[component]
fn StepVideo(
    src: String,
    label: String,
    #[prop(optional)] active: Option<Memo<bool>>,
) -> impl IntoView {
    let video_ref = NodeRef::<leptos::html::Video>::new();
    Effect::new(move |_| {
        if let Some(video) = video_ref.get() {
            // Autoplay only works when the element is muted as a property.
            video.set_muted(true);
            let _ = video.set_attribute("muted", "");
            let _ = video.set_attribute("playsinline", "");
            if let Some(is_active) = active {
                if is_active.get() {
                    if video.ready_state() == 0 {
                        video.load();
                    }
                    let _ = video.play();
                } else {
                    let _ = video.pause();
                }
            }
        }
    });
    let poster = poster_for(&src);
    let preload = if active.is_some() { "metadata" } else { "none" };
    view! {
        <video
            node_ref=video_ref
            src=src
            muted=true
            loop=true
            playsinline=true
            preload=preload
            poster=poster
            aria-label=label
        ></video>
    }
}

#[component]
pub fn StepsSection() -> impl IntoView {
    let data = home();
    let steps = &data.steps.items;
    let count = steps.len().max(1);
    let scroll = expect_context::<RwSignal<f64>>();
    let viewport = expect_context::<RwSignal<(f64, f64)>>();

    let progress = Memo::new(move |_| pinned_progress("steps", scroll.get(), viewport.get().1));
    let active = Memo::new(move |_| ((progress.get() * count as f64).floor() as usize).min(count - 1));
    let local_progress = move |index: usize| -> f64 {
        (progress.get() * count as f64 - index as f64).clamp(0.0, 1.0)
    };
    // The first heading is already visible while the section scrolls into view.
    let entry = Memo::new(move |_| {
        let (top, _) = doc_metrics("steps");
        let vh = viewport.get().1;
        ((scroll.get() + vh - top) / (vh * 0.8)).clamp(0.0, 1.0)
    });

    // Per-character reveal, like the original step headings.
    let char_totals: Vec<usize> = steps
        .iter()
        .map(|step| step.lines.iter().map(|line| line.chars().count()).sum())
        .collect();

    view! {
        <section id="steps" class="steps-section">
            // ------------------------- Desktop pinned story -------------------------
            <div class="steps-desktop">
                <div class="steps-pin">
                    <div class="steps-frame" aria-hidden="true">
                        <span class="steps-vline steps-vline--mid"></span>
                        <span class="steps-hline steps-hline--top"></span>
                        <span class="steps-hline steps-hline--bottom"></span>
                        <span class="steps-corner steps-corner--tl"></span>
                        <span class="steps-corner steps-corner--tm"></span>
                        <span class="steps-corner steps-corner--tr"></span>
                        <span class="steps-corner steps-corner--bl"></span>
                        <span class="steps-corner steps-corner--bm"></span>
                        <span class="steps-corner steps-corner--br"></span>
                    </div>

                    <div class="steps-grid">
                        <div class="steps-text-col">
                            {steps
                                .iter()
                                .enumerate()
                                .map(|(step_index, step)| {
                                    let total = char_totals
                                        .get(step_index)
                                        .copied()
                                        .unwrap_or(1)
                                        .max(1);
                                    view! {
                                        <div
                                            class=move || {
                                                format!(
                                                    "step-copy {}",
                                                    if active.get() == step_index { "is-active" } else { "" }
                                                )
                                            }
                                        >
                                            <h2 class="step-heading">
                                                {step
                                                    .lines
                                                    .iter()
                                                    .enumerate()
                                                    .map(|(line_index, line)| {
                                                        let offset: usize = step.lines[..line_index]
                                                            .iter()
                                                            .map(|l| l.chars().count())
                                                            .sum();
                                                        view! {
                                                            <span class="step-line">
                                                                {line
                                                                    .chars()
                                                                    .enumerate()
                                                                    .map(|(ci, ch)| {
                                                                        let char_id = offset + ci;
                                                                        let frac =
                                                                            char_id as f64 / total as f64;
                                                                        let text = if ch == ' ' {
                                                                            " ".to_string()
                                                                        } else {
                                                                            ch.to_string()
                                                                        };
                                                                        view! {
                                                                            <span
                                                                                class="step-char"
                                                                                style=move || {
                                                                                    let on = if step_index == 0 {
                                                                                        (entry.get() * 1.15 - frac * 0.95) / 0.12
                                                                                    } else {
                                                                                        (local_progress(step_index) * 1.6 - frac * 1.1) / 0.12
                                                                                    }
                                                                                    .clamp(0.0, 1.0);
                                                                                    format!("opacity: {:.3};", on)
                                                                                }
                                                                            >
                                                                                {text}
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
                                    }
                                })
                                .collect_view()}
                        </div>

                        <div class="steps-media-col">
                            {steps
                                .iter()
                                .enumerate()
                                .map(|(step_index, step)| {
                                    let is_active = Memo::new(move |_| {
                                        viewport.get().0 > 991.0 && active.get() == step_index
                                    });
                                    view! {
                                        <div
                                            class=move || {
                                                format!(
                                                    "step-visual {}",
                                                    if active.get() == step_index { "is-active" } else { "" }
                                                )
                                            }
                                            aria-hidden=move || {
                                                if active.get() == step_index { "false" } else { "true" }
                                            }
                                        >
                                            <StepVideo
                                                src=step.video.clone()
                                                label=step.label.clone()
                                                active=is_active
                                            />
                                        </div>
                                    }
                                })
                                .collect_view()}
                        </div>
                    </div>
                </div>
            </div>

            // ------------------------- Mobile stacked story -------------------------
            <div class="steps-mobile">
                <div class="container">
                    {steps
                        .iter()
                        .map(|step| {
                            let is_mobile_view = Memo::new(move |_| viewport.get().0 <= 991.0);
                            view! {
                                <article class="step-mobile">
                                    <h2 class="step-mobile-heading">{step.text.clone()}</h2>
                                    <div class="step-mobile-media">
                                        <StepVideo
                                            src=step.video.clone()
                                            label=step.label.clone()
                                            active=is_mobile_view
                                        />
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
