use leptos::prelude::*;

use crate::components::icons::ArrowLeft;
use crate::data::site;
use crate::utils::query_param;

/// Local sign-in / sign-up screen replacing external `login.abatable.com`.
/// Client-side preview UI only — no credentials are transmitted or stored.
#[component]
pub fn LoginPage() -> impl IntoView {
    let initial_signup = query_param("mode") == "signup";
    let is_signup = RwSignal::new(initial_signup);
    let submitted = RwSignal::new(false);
    let logo = site().nav.logo_dark.clone();

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        submitted.set(true);
    };

    view! {
        <section class="login-page">
            <div class="login-bg" aria-hidden="true">
                <img src="/assets/images/bg/preloader-bg.webp" alt="" loading="eager" />
                <div class="login-bg-overlay"></div>
            </div>
            <div class="container login-container">
                <a class="login-back" href="/">
                    <ArrowLeft />
                    <span>"Back to Abatable"</span>
                </a>
                <div class="login-card">
                    <div class="login-brand">
                        <img src=logo alt="Abatable" loading="eager" />
                    </div>
                    <h1 class="login-title">
                        {move || if is_signup.get() { "Create your account" } else { "Sign in to Abatable" }}
                    </h1>
                    <p class="login-subtitle">
                        {move || {
                            if is_signup.get() {
                                "Request access to Abatable's environmental asset platform."
                            } else {
                                "Enter your email and password to continue to the platform."
                            }
                        }}
                    </p>

                    {move || {
                        if submitted.get() {
                            view! {
                                <div class="login-notice">
                                    <p>
                                        <strong>
                                            {if is_signup.get() { "Account request previewed." } else { "Sign-in previewed." }}
                                        </strong>
                                        " Authentication is disabled in this preview environment, so no credentials were sent."
                                    </p>
                                    <div class="login-notice-actions">
                                        <a class="btn-main" href="/platform"><span>"Explore platform"</span></a>
                                        <button
                                            type="button"
                                            class="btn-main btn-secondary"
                                            on:click=move |_| submitted.set(false)
                                        >
                                            <span>"Back to form"</span>
                                        </button>
                                    </div>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <form class="login-form" on:submit=on_submit>
                                    {move || if is_signup.get() {
                                        view! {
                                            <label class="login-field">
                                                <span>"Full name"</span>
                                                <input type="text" name="name" autocomplete="name" placeholder="Jane Doe" required />
                                            </label>
                                        }.into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                    <label class="login-field">
                                        <span>"Work email"</span>
                                        <input type="email" name="email" autocomplete="email" placeholder="you@company.com" required />
                                    </label>
                                    <label class="login-field">
                                        <span>"Password"</span>
                                        <input type="password" name="password" autocomplete="current-password" placeholder="Enter your password" required />
                                    </label>
                                    <button type="submit" class="btn-main login-submit">
                                        <span>{move || if is_signup.get() { "Request access" } else { "Continue" }}</span>
                                    </button>
                                </form>
                                <div class="login-switch">
                                    {move || if is_signup.get() {
                                        view! {
                                            <span>"Already have an account? "</span>
                                            <button type="button" on:click=move |_| { is_signup.set(false); submitted.set(false); }>
                                                "Sign in"
                                            </button>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <span>"New to Abatable? "</span>
                                            <button type="button" on:click=move |_| { is_signup.set(true); submitted.set(false); }>
                                                "Create account"
                                            </button>
                                        }.into_any()
                                    }}
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </section>
    }
}
