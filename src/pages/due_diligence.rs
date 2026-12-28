use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/due-diligence`.
///
/// In-depth environmental asset due diligence. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/due-diligence"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn DueDiligencePage() -> impl IntoView {
    view! { <InnerPage slug="/due-diligence" /> }
}
