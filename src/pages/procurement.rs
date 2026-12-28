use leptos::prelude::*;

use crate::pages::inner::InnerPage;

/// Page for `/procurement`.
///
/// Run a carbon credit RFP with Abatable. The copy, images and section list for this page live in
/// `src/data/pages.json` under the key `"/procurement"`. Edit that file to
/// change text or images without touching Rust code.
#[component]
pub fn ProcurementPage() -> impl IntoView {
    view! { <InnerPage slug="/procurement" /> }
}
