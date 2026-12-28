use leptos::prelude::*;

use crate::utils::{is_external, local_href};

/// Primary call-to-action link. In-app paths navigate inside the replica;
/// external destinations open in a new tab.
#[component]
pub fn ActionButton(
    label: String,
    href: String,
    #[prop(optional, into)] class: String,
) -> impl IntoView {
    let target_href = local_href(&href);
    let external = is_external(&target_href);
    view! {
        <a
            class=format!("btn-main {class}")
            href=target_href
            target=if external { Some("_blank") } else { None }
            rel=if external { Some("noopener noreferrer") } else { None }
        >
            <span>{label}</span>
        </a>
    }
}
