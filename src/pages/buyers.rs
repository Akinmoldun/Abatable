use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/buyers`.
///
/// Corporate environmental market solutions. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/buyers"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn BuyersPage() -> impl IntoView {
    view! { <InnerPage slug="/buyers" /> }
}
