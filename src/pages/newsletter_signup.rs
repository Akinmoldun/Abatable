use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/newsletter-signup`.
///
/// Sign up to our newsletter. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/newsletter-signup"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn NewsletterSignupPage() -> impl IntoView {
    view! { <InnerPage slug="/newsletter-signup" /> }
}
