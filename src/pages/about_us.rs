use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/about-us`.
///
/// About us: climate and environmental market experts. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/about-us"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn AboutUsPage() -> impl IntoView {
    view! { <InnerPage slug="/about-us" /> }
}
