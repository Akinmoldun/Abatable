use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/terms-and-conditions`.
///
/// Terms of Service. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/terms-and-conditions"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn TermsAndConditionsPage() -> impl IntoView {
    view! { <InnerPage slug="/terms-and-conditions" /> }
}
