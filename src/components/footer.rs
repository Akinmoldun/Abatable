use leptos::prelude::*;

use crate::components::button::ActionButton;
use crate::data::site;
use crate::utils::{is_external, local_href};

#[component]
pub fn SiteFooter() -> impl IntoView {
    let data = site();
    let footer = &data.footer;
    let year = js_sys::Date::new_0().get_full_year();

    view! {
        <footer class="footer-wrap">
            <h2 class="sr-only">"Footer"</h2>
            <div class="footer-contain">
                <div class="footer-layout">
                    <div class="footer-content">
                        <a class="footer-logo" href="/" aria-label="Abatable home">
                            <img src=data.nav.logo_light.clone() alt="Abatable" />
                        </a>
                        <div class="footer-social">
                            <h3 class="footer-statement">{footer.statement.clone()}</h3>
                            <ActionButton
                                label=footer.contact.label.clone()
                                href=footer.contact.href.clone()
                                class="btn-contact"
                            />
                        </div>
                    </div>

                    <div class="footer-groups">
                        {footer
                            .groups
                            .iter()
                            .map(|group| {
                                view! {
                                    <section class="footer-group">
                                        <h3 class="footer-group-title">{group.title.clone()}</h3>
                                        <div class="footer-links">
                                            {group
                                                .links
                                                .iter()
                                                .map(|link| {
                                                    let target_href = local_href(&link.href);
                                                    let external = is_external(&target_href);
                                                    view! {
                                                        <a
                                                            class="footer-link"
                                                            href=target_href
                                                            target=if external { Some("_blank") } else { None }
                                                            rel=if external { Some("noopener noreferrer") } else { None }
                                                        >
                                                            {link.label.clone()}
                                                        </a>
                                                    }
                                                })
                                                .collect_view()}
                                        </div>
                                    </section>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            </div>

            <div class="footer-bottom">
                <div class="footer-contain">
                    <div class="footer-bottom-layout">
                        <div class="footer-bottom-details">
                            <p class="footer-copy">
                                "Copyright © " {year.to_string()} " " {footer.copyright.clone()}
                            </p>
                        </div>
                        <div class="footer-bottom-links">
                            <div class="footer-legal">
                                {footer
                                    .legal_links
                                    .iter()
                                    .map(|link| {
                                        let target_href = local_href(&link.href);
                                        let external = is_external(&target_href);
                                        view! {
                                            <a
                                                class="footer-legal-link"
                                                href=target_href
                                                target=if external { Some("_blank") } else { None }
                                                rel=if external { Some("noopener noreferrer") } else { None }
                                            >
                                                {link.label.clone()}
                                            </a>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                            <div class="footer-badges">
                                {footer
                                    .badges
                                    .iter()
                                    .map(|badge| {
                                        let cls = format!("footer-badge footer-badge--{}", badge.class);
                                        view! {
                                            <img
                                                class=cls
                                                src=badge.image.clone()
                                                alt=badge.alt.clone()
                                                loading="lazy"
                                            />
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    </div>
                </div>
            </div>
        </footer>
    }
}
