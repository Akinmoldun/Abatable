use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/resources/blog`.
///
/// Blog. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/resources/blog"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn ResourcesBlogPage() -> impl IntoView {
    view! { <InnerPage slug="/resources/blog" /> }
}
