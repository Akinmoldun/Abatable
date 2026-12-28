use leptos::prelude::*;

#[component]
pub fn ChevronDown(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg class=format!("ui-icon {class}") width="18" height="18" viewBox="0 0 18 18" fill="none" aria-hidden="true">
            <path d="M8.96307 12.7974C9.36177 12.6472 9.59478 11.9948 9.84851 11.6168C10.62 10.2602 11.0757 9.4731 11.9093 8.20968C12.1682 7.8058 12.4737 7.35013 12.7171 6.95143C12.888 6.6304 13.1987 6.23687 12.8207 6.04528C10.3767 5.74496 7.97408 5.87959 5.47311 6.02975C4.32878 6.19027 5.59221 7.51065 5.80968 8.06987C6.66923 9.58184 7.30094 10.5812 8.2278 12.0569C8.41421 12.3313 8.63168 12.7456 8.90094 12.7974H8.95789H8.96307Z" fill="currentColor"></path>
        </svg>
    }
}

#[component]
pub fn ArrowLeft() -> impl IntoView {
    view! {
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <path d="M19 12H5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
            <path d="M12 5L5 12L12 19" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn ArrowRight() -> impl IntoView {
    view! {
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <path d="M5 12H19" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
            <path d="M12 5L19 12L12 19" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn ArrowUp() -> impl IntoView {
    view! {
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <path d="M12 19V5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
            <path d="M5 12L12 5L19 12" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn ArrowDown() -> impl IntoView {
    view! {
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <path d="M12 5V19" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
            <path d="M19 12L12 19L5 12" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
    }
}

#[component]
pub fn PlayTriangle(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg class=format!("ui-icon {class}") width="24" height="24" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <path d="M8 5.5V18.5L19 12L8 5.5Z" />
        </svg>
    }
}

#[component]
pub fn PauseIcon(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <svg class=format!("ui-icon {class}") width="24" height="24" viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
            <rect x="6" y="5" width="4" height="14" rx="1" />
            <rect x="14" y="5" width="4" height="14" rx="1" />
        </svg>
    }
}

#[component]
pub fn CloseIcon() -> impl IntoView {
    view! {
        <svg width="24" height="24" viewBox="0 0 24 24" fill="none" aria-hidden="true">
            <path d="M6 6L18 18M18 6L6 18" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
        </svg>
    }
}

#[component]
pub fn MenuIcon() -> impl IntoView {
    view! {
        <svg width="26" height="18" viewBox="0 0 26 18" fill="none" aria-hidden="true">
            <path d="M1 2H25M1 9H25M1 16H25" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" />
        </svg>
    }
}
