use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/resources/webinars-events`.
///
/// Webinars and events. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/resources/webinars-events"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn ResourcesWebinarsEventsPage() -> impl IntoView {
    view! { <InnerPage slug="/resources/webinars-events" /> }
}
