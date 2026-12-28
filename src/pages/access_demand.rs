use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/access-demand`.
///
/// Access buyers for your carbon projects. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/access-demand"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn AccessDemandPage() -> impl IntoView {
    view! { <InnerPage slug="/access-demand" /> }
}
