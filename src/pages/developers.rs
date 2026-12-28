use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/developers`.
///
/// Carbon market access for project developers. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/developers"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn DevelopersPage() -> impl IntoView {
    view! { <InnerPage slug="/developers" /> }
}
