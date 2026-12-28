use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/talk-to-us-about-your-net-zero-strategy`.
///
/// Talk to us about your net-zero strategy. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/talk-to-us-about-your-net-zero-strategy"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn TalkToUsPage() -> impl IntoView {
    view! { <InnerPage slug="/talk-to-us-about-your-net-zero-strategy" /> }
}
