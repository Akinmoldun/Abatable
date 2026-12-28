use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/resources/case-studies`.
///
/// Case studies. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/resources/case-studies"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn ResourcesCaseStudiesPage() -> impl IntoView {
    view! { <InnerPage slug="/resources/case-studies" /> }
}
