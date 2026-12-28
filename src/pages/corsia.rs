use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/corsia`.
///
/// CORSIA carbon credit compliance. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/corsia"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn CorsiaPage() -> impl IntoView {
    view! { <InnerPage slug="/corsia" /> }
}
