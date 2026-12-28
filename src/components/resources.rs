use leptos::prelude::*;

use crate::components::button::ActionButton;
use crate::data::home;
use crate::utils::{is_external, local_href};

#[component]
pub fn ResourcesSection() -> impl IntoView {
    let data = home();
    let resources = &data.resources;

    view! {
        <section id="resources" class="resources-section">
            <div class="container resources-contain">
                <div class="resources-header">
                    <h2 class="resources-heading">{resources.heading.clone()}</h2>
                    <ActionButton
                        label=resources.button.label.clone()
                        href=resources.button.href.clone()
                        class="resources-cta"
                    />
                </div>

                <div class="resources-grid">
                    {resources
                        .cards
                        .iter()
                        .map(|card| {
                            let target_href = local_href(&card.href);
                            let external = is_external(&target_href);
                            view! {
                                <a
                                    class="resource-card"
                                    href=target_href
                                    target=if external { Some("_blank") } else { None }
                                    rel=if external { Some("noopener noreferrer") } else { None }
                                >
                                    <span class="resource-card-media">
                                        <img
                                            src=card.image.clone()
                                            alt=card.image_alt.clone()
                                            loading="lazy"
                                        />
                                    </span>
                                    <span class="resource-card-content">
                                        <span class="resource-card-title">{card.title.clone()}</span>
                                        <span class="resource-card-details">
                                            <span class="resource-tag">{card.category.clone()}</span>
                                            <span class="resource-date">{card.date.clone()}</span>
                                        </span>
                                    </span>
                                </a>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}
