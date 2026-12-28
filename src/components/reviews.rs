use leptos::prelude::*;

use crate::components::icons::{ArrowLeft, ArrowRight};
use crate::data::home;
use crate::utils::{every, is_external, local_href};

#[component]
pub fn ReviewsSection() -> impl IntoView {
    let data = home();
    let reviews = &data.reviews;
    let count = reviews.len().max(1);
    let (active, set_active) = signal(0usize);

    every(7000, move || {
        set_active.update(|index| *index = (*index + 1) % count);
    });

    let previous = move |_| {
        set_active.update(|index| *index = (*index + count - 1) % count);
    };
    let next = move |_| {
        set_active.update(|index| *index = (*index + 1) % count);
    };

    view! {
        <section id="reviews" class="reviews-section">
            <div class="container reviews-contain">
                <div class="reviews-stage">
                    <div class="review-stack">
                        {reviews
                            .iter()
                            .enumerate()
                            .map(|(index, review)| {
                                view! {
                                    <article
                                        class=move || {
                                            format!(
                                                "review-card {}",
                                                if active.get() == index { "is-active" } else { "" }
                                            )
                                        }
                                        aria-hidden=move || {
                                            if active.get() == index { "false" } else { "true" }
                                        }
                                    >
                                        <div class="review-dashes" aria-hidden="true">
                                            <span></span>
                                            <span></span>
                                            <span></span>
                                            <span></span>
                                        </div>

                                        <div class="review-grid">
                                            <div class="review-side">
                                                <div class="review-side-header">
                                                    <div class="review-label">{review.label.clone()}</div>
                                                    {review
                                                        .link
                                                        .as_ref()
                                                        .map(|href| {
                                                            let target_href = local_href(href);
                                                            let external = is_external(&target_href);
                                                            view! {
                                                                <a
                                                                    class="review-link"
                                                                    href=target_href
                                                                    target=if external { Some("_blank") } else { None }
                                                                    rel=if external { Some("noopener noreferrer") } else { None }
                                                                >
                                                                    "Read case study"
                                                                </a>
                                                            }
                                                        })}
                                                </div>
                                                <img
                                                    class="review-logo"
                                                    src=review.logo.clone()
                                                    alt=review.logo_alt.clone()
                                                    loading="lazy"
                                                />
                                            </div>

                                            <div class="review-main">
                                                <blockquote class="review-quote">
                                                    <p>{review.quote.clone()}</p>
                                                </blockquote>
                                                <div class="review-client">
                                                    <img
                                                        class="review-avatar"
                                                        src=review.avatar.clone()
                                                        alt=""
                                                        loading="lazy"
                                                    />
                                                    <div class="review-client-name">
                                                        {review.client.clone()}
                                                    </div>
                                                </div>
                                            </div>
                                        </div>
                                    </article>
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="review-controls">
                        <button
                            type="button"
                            class="review-btn"
                            aria-label="Previous testimonial"
                            on:click=previous
                        >
                            <ArrowLeft />
                        </button>
                        <button
                            type="button"
                            class="review-btn"
                            aria-label="Next testimonial"
                            on:click=next
                        >
                            <ArrowRight />
                        </button>
                    </div>
                </div>
            </div>
        </section>
    }
}
