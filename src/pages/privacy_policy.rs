use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/privacy-policy`.
///
/// Privacy Policy. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/privacy-policy"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn PrivacyPolicyPage() -> impl IntoView {
    view! { <InnerPage slug="/privacy-policy" /> }
}
