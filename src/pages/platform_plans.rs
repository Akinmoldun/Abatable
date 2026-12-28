use leptos::prelude::*;

use crate::components::button::ActionButton;
use crate::pages::inner::InnerPage;

/// Page for `/platform-plans`.
///
/// The live `https://abatable.com/platform-plans` route currently serves an
/// unfinished placeholder page (`"Hello Osmo"`), so `pages.json` has no blocks
/// for it. Render a clean fallback with links back to `/platform` and `/contact-us`.
#[component]
pub fn PlatformPlansPage() -> impl IntoView {
    let has_blocks = crate::data::page("/platform-plans")
        .map(|p| !p.blocks.is_empty())
        .unwrap_or(false);

    if has_blocks {
        view! { <InnerPage slug="/platform-plans" /> }.into_any()
    } else {
        view! {
            <div class="inner-page">
                <section class="inner-hero">
                    <div class="container">
                        <div class="inner-eyebrow">"Platform plans"</div>
                        <h1 class="inner-title">"Tailored access for your team"</h1>
                        <p class="inner-paragraph">
                            "Plan details are not published yet. Explore the Abatable Platform or speak with our team to find the right setup for your organisation."
                        </p>
                        <div class="platform-plans-actions">
                            <ActionButton label="Explore the platform".to_string() href="/platform".to_string() />
                            <ActionButton label="Talk to us".to_string() href="/contact-us".to_string() class="btn-secondary" />
                        </div>
                    </div>
                </section>
            </div>
        }.into_any()
    }
}
