use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/investors`.
///
/// Environmental market solutions for investors. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/investors"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn InvestorsPage() -> impl IntoView {
    view! { <InnerPage slug="/investors" /> }
}
