use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/contact-us`.
///
/// Contact Abatable's environmental market team. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/contact-us"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn ContactUsPage() -> impl IntoView {
    view! { <InnerPage slug="/contact-us" /> }
}
