use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/platform`.
///
/// The Abatable platform for environmental markets. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/platform"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn PlatformPage() -> impl IntoView {
    view! { <InnerPage slug="/platform" /> }
}
