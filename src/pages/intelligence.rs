use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/intelligence`.
///
/// Environmental market intelligence and data. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/intelligence"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn IntelligencePage() -> impl IntoView {
    view! { <InnerPage slug="/intelligence" /> }
}
