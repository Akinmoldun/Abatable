use leptos::prelude::*;

use crate::components::button::ActionButton;
use crate::data::home;

#[component]
pub fn CtaSection() -> impl IntoView {
    let data = home();
    let cta = &data.cta;

    view! {
        <section id="cta" class="cta-section">
            <div class="cta-bg" aria-hidden="true">
                <img src=cta.background.clone() alt="" loading="lazy" />
                <div class="cta-bg-overlay"></div>
            </div>

            <div class="cta-frame-wrap">
                <div class="cta-frame">
                    <div class="cta-frame-markers" aria-hidden="true">
                        <span class="cta-corner cta-corner--tl"></span>
                        <span class="cta-corner cta-corner--tr"></span>
                        <span class="cta-corner cta-corner--bl"></span>
                        <span class="cta-corner cta-corner--br"></span>
                    </div>

                    <div class="cta-content">
                        <h2 class="cta-heading">
                            {cta
                                .heading_lines
                                .iter()
                                .map(|line| view! { <span class="cta-heading-line">{line.clone()}</span> " " })
                                .collect_view()}
                        </h2>
                        <ActionButton
                            label=cta.button.label.clone()
                            href=cta.button.href.clone()
                            class="cta-btn"
                        />
                    </div>
                </div>
            </div>
        </section>
    }
}
