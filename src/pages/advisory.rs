use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/advisory`.
///
/// Build a credible climate strategy. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/advisory"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn AdvisoryPage() -> impl IntoView {
    view! { <InnerPage slug="/advisory" /> }
}
