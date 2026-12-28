use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/resources`.
///
/// Environmental market resources and insights. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/resources"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn ResourcesPage() -> impl IntoView {
    view! { <InnerPage slug="/resources" /> }
}
