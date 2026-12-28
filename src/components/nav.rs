use leptos::prelude::*;

use crate::components::icons::{ChevronDown, CloseIcon, MenuIcon};
use crate::data::{site, MenuColumn};
use crate::utils::{is_external, local_href, lock_body_scroll, on_window_event, window};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Panel {
    Solutions,
    Resources,
}

fn columns_view(columns: &'static [MenuColumn], open: RwSignal<Option<Panel>>) -> AnyView {
    columns
        .iter()
        .map(|column| {
            view! {
                <div class="nav-col">
                    <div class="nav-col-label">{column.title.clone()}</div>
                    <div class="nav-col-list">
                        {column
                            .items
                            .iter()
                            .map(|item| {
                                let target_href = local_href(&item.href);
                                let external = is_external(&target_href);
                                view! {
                                    <a
                                        class="nav-panel-link"
                                        href=target_href
                                        target=if external { Some("_blank") } else { None }
                                        rel=if external { Some("noopener noreferrer") } else { None }
                                        on:click=move |_| open.set(None)
                                    >
                                        <span class="nav-panel-icon">
                                            <img src=item.icon.clone() alt="" loading="eager" />
                                        </span>
                                        <span class="nav-panel-copy">
                                            <span class="nav-panel-title">{item.title.clone()}</span>
                                            <span class="nav-panel-desc">{item.description.clone()}</span>
                                        </span>
                                    </a>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
            }
        })
        .collect_view()
        .into_any()
}

#[component]
pub fn SiteNav() -> impl IntoView {
    let data = site();
    let scroll = expect_context::<RwSignal<f64>>();

    let open = RwSignal::new(None::<Panel>);
    let mobile_open = RwSignal::new(false);
    let mobile_panel = RwSignal::new(None::<Panel>);
    let hidden = RwSignal::new(false);
    let last_y = StoredValue::new(0.0_f64);

    // Hide the desktop bar while scrolling down, show it again on scroll up.
    Effect::new(move |_| {
        let y = scroll.get();
        let previous = last_y.get_value();
        if y < 90.0
            || y < previous - 2.0
            || open.get_untracked().is_some()
            || mobile_open.get_untracked()
        {
            hidden.set(false);
        } else if y > previous + 2.0 && y > 150.0 {
            hidden.set(true);
        }
        last_y.set_value(y);
    });

    Effect::new(move |_| {
        lock_body_scroll(mobile_open.get());
    });

    on_window_event("resize", move || {
        if window().inner_width().ok().and_then(|v| v.as_f64()).unwrap_or(0.0) > 991.0 {
            mobile_open.set(false);
        }
    });

    let close_desktop = move |_| open.set(None);

    let sign_in_href = local_href(&data.nav.actions.sign_in.href);
    let sign_in_ext = is_external(&sign_in_href);
    let talk_href = local_href(&data.nav.actions.talk_to_us.href);
    let talk_ext = is_external(&talk_href);
    let featured_href = local_href(&data.nav.resources.featured.href);
    let featured_ext = is_external(&featured_href);

    view! {
        <div
            class=move || {
                format!(
                    "nav-backdrop {}",
                    if open.get().is_some() && !mobile_open.get() { "is-open" } else { "" }
                )
            }
            on:click=close_desktop
            aria-hidden="true"
        ></div>

        <nav
            class=move || {
                format!(
                    "site-nav {}",
                    if hidden.get() && !mobile_open.get() { "is-hidden" } else { "" }
                )
            }
            aria-label="Main navigation"
        >
            <div
                class=move || {
                    format!("nav-shell {}", if open.get().is_some() { "is-open" } else { "" })
                }
                on:mouseleave=move |_| {
                    if !mobile_open.get_untracked() {
                        open.set(None);
                    }
                }
            >
                <div class="nav-bar">
                    <a
                        class="nav-logo"
                        href=local_href(&data.nav.home_href)
                        aria-label="Abatable home"
                        on:click=move |_| {
                            open.set(None);
                            mobile_open.set(false);
                        }
                    >
                        <img src=data.nav.logo_dark.clone() alt="Abatable" />
                    </a>

                    <div class="nav-links">
                        {data
                            .nav
                            .links
                            .iter()
                            .map(|link| {
                                match link.panel.as_deref() {
                                    Some("solutions") => {
                                        let label = link.label.clone();
                                        view! {
                                            <button
                                                type="button"
                                                class=move || {
                                                    format!(
                                                        "nav-link {}",
                                                        if open.get() == Some(Panel::Solutions) { "is-open" } else { "" }
                                                    )
                                                }
                                                aria-expanded=move || if open.get() == Some(Panel::Solutions) { "true" } else { "false" }
                                                on:mouseenter=move |_| open.set(Some(Panel::Solutions))
                                                on:focus=move |_| open.set(Some(Panel::Solutions))
                                                on:click=move |_| {
                                                    open.update(|cur| {
                                                        *cur = if *cur == Some(Panel::Solutions) { None } else { Some(Panel::Solutions) };
                                                    });
                                                }
                                            >
                                                <span>{label}</span>
                                                <ChevronDown class="nav-chev" />
                                            </button>
                                        }
                                            .into_any()
                                    }
                                    Some("resources") => {
                                        let label = link.label.clone();
                                        view! {
                                            <button
                                                type="button"
                                                class=move || {
                                                    format!(
                                                        "nav-link {}",
                                                        if open.get() == Some(Panel::Resources) { "is-open" } else { "" }
                                                    )
                                                }
                                                aria-expanded=move || if open.get() == Some(Panel::Resources) { "true" } else { "false" }
                                                on:mouseenter=move |_| open.set(Some(Panel::Resources))
                                                on:focus=move |_| open.set(Some(Panel::Resources))
                                                on:click=move |_| {
                                                    open.update(|cur| {
                                                        *cur = if *cur == Some(Panel::Resources) { None } else { Some(Panel::Resources) };
                                                    });
                                                }
                                            >
                                                <span>{label}</span>
                                                <ChevronDown class="nav-chev" />
                                            </button>
                                        }
                                            .into_any()
                                    }
                                    _ => {
                                        let label = link.label.clone();
                                        let target_href = local_href(link.href.as_deref().unwrap_or_default());
                                        let external = is_external(&target_href);
                                        view! {
                                            <a
                                                class="nav-link"
                                                href=target_href
                                                target=if external { Some("_blank") } else { None }
                                                rel=if external { Some("noopener noreferrer") } else { None }
                                                on:click=move |_| open.set(None)
                                            >
                                                <span>{label}</span>
                                            </a>
                                        }
                                            .into_any()
                                    }
                                }
                            })
                            .collect_view()}
                    </div>

                    <div class="nav-actions">
                        <a
                            class="nav-signin"
                            href=sign_in_href.clone()
                            target=if sign_in_ext { Some("_blank") } else { None }
                            rel=if sign_in_ext { Some("noopener noreferrer") } else { None }
                        >
                            {data.nav.actions.sign_in.label.clone()}
                        </a>
                        <a
                            class="nav-talk"
                            href=talk_href.clone()
                            target=if talk_ext { Some("_blank") } else { None }
                            rel=if talk_ext { Some("noopener noreferrer") } else { None }
                            on:click=move |_| open.set(None)
                        >
                            {data.nav.actions.talk_to_us.label.clone()}
                        </a>
                    </div>

                    <div class="nav-mobile-actions">
                        <button
                            type="button"
                            class="nav-burger"
                            aria-label=move || if mobile_open.get() { "Close menu" } else { "Open menu" }
                            aria-expanded=move || if mobile_open.get() { "true" } else { "false" }
                            on:click=move |_| {
                                let next = !mobile_open.get_untracked();
                                mobile_open.set(next);
                                mobile_panel.set(None);
                                open.set(None);
                            }
                        >
                            {move || {
                                if mobile_open.get() {
                                    view! { <CloseIcon /> }.into_any()
                                } else {
                                    view! { <MenuIcon /> }.into_any()
                                }
                            }}
                        </button>
                    </div>
                </div>

                // ------------------------- Solutions panel -------------------------
                <div
                    class=move || {
                        format!(
                            "nav-panel {}",
                            if open.get() == Some(Panel::Solutions) { "is-open" } else { "" }
                        )
                    }
                    on:mouseenter=move |_| open.set(Some(Panel::Solutions))
                >
                    {columns_view(data.nav.solutions.columns.as_slice(), open)}
                </div>

                // ------------------------- Resources panel -------------------------
                <div
                    class=move || {
                        format!(
                            "nav-panel {}",
                            if open.get() == Some(Panel::Resources) { "is-open" } else { "" }
                        )
                    }
                    on:mouseenter=move |_| open.set(Some(Panel::Resources))
                >
                    {columns_view(data.nav.resources.columns.as_slice(), open)}
                    <div class="nav-col nav-col--featured">
                        <div class="nav-col-label">{data.nav.resources.featured.eyebrow.clone()}</div>
                        <a
                            class="nav-featured"
                            href=featured_href.clone()
                            target=if featured_ext { Some("_blank") } else { None }
                            rel=if featured_ext { Some("noopener noreferrer") } else { None }
                            on:click=move |_| open.set(None)
                        >
                            <span class="nav-featured-media">
                                <img
                                    src=data.nav.resources.featured.image.clone()
                                    alt=data.nav.resources.featured.image_alt.clone()
                                    loading="eager"
                                />
                            </span>
                            <span class="nav-featured-title">{data.nav.resources.featured.title.clone()}</span>
                            <span class="nav-featured-meta">{data.nav.resources.featured.meta.clone()}</span>
                        </a>
                    </div>
                </div>
            </div>
        </nav>

        // ------------------------- Mobile menu -------------------------
        <div
            class=move || {
                format!("mobile-menu {}", if mobile_open.get() { "is-open" } else { "" })
            }
            aria-hidden=move || if mobile_open.get() { "false" } else { "true" }
        >
            <div class="mobile-menu-inner">
                {data
                    .nav
                    .links
                    .iter()
                    .map(|link| match link.panel.as_deref() {
                        Some("solutions") => view! {
                            <div class="mobile-link-block">
                                <button
                                    type="button"
                                    class=move || {
                                        format!(
                                            "mobile-link mobile-link--button {}",
                                            if mobile_panel.get() == Some(Panel::Solutions) { "is-open" } else { "" }
                                        )
                                    }
                                    aria-expanded=move || if mobile_panel.get() == Some(Panel::Solutions) { "true" } else { "false" }
                                    on:click=move |_| {
                                        mobile_panel.update(|cur| {
                                            *cur = if *cur == Some(Panel::Solutions) { None } else { Some(Panel::Solutions) };
                                        });
                                    }
                                >
                                    <span>"Solutions"</span>
                                    <ChevronDown class="mobile-chev" />
                                </button>
                                <div
                                    class=move || {
                                        format!(
                                            "mobile-sub {}",
                                            if mobile_panel.get() == Some(Panel::Solutions) { "is-open" } else { "" }
                                        )
                                    }
                                >
                                    {data
                                        .nav
                                        .solutions
                                        .columns
                                        .iter()
                                        .flat_map(|c| c.items.iter())
                                        .map(|item| {
                                            let target_href = local_href(&item.href);
                                            let external = is_external(&target_href);
                                            view! {
                                                <a
                                                    class="mobile-sub-link"
                                                    href=target_href
                                                    target=if external { Some("_blank") } else { None }
                                                    rel=if external { Some("noopener noreferrer") } else { None }
                                                    on:click=move |_| mobile_open.set(false)
                                                >
                                                    <span class="nav-panel-icon">
                                                        <img src=item.icon.clone() alt="" loading="eager" />
                                                    </span>
                                                    <span class="nav-panel-copy">
                                                        <span class="nav-panel-title">{item.title.clone()}</span>
                                                        <span class="nav-panel-desc">{item.description.clone()}</span>
                                                    </span>
                                                </a>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            </div>
                        }
                            .into_any(),
                        Some("resources") => {
                            let featured_href = featured_href.clone();
                            view! {
                                <div class="mobile-link-block">
                                    <button
                                        type="button"
                                        class=move || {
                                            format!(
                                                "mobile-link mobile-link--button {}",
                                                if mobile_panel.get() == Some(Panel::Resources) { "is-open" } else { "" }
                                            )
                                        }
                                        aria-expanded=move || if mobile_panel.get() == Some(Panel::Resources) { "true" } else { "false" }
                                        on:click=move |_| {
                                            mobile_panel.update(|cur| {
                                                *cur = if *cur == Some(Panel::Resources) { None } else { Some(Panel::Resources) };
                                            });
                                        }
                                    >
                                        <span>"Resources"</span>
                                        <ChevronDown class="mobile-chev" />
                                    </button>
                                    <div
                                        class=move || {
                                            format!(
                                                "mobile-sub {}",
                                                if mobile_panel.get() == Some(Panel::Resources) { "is-open" } else { "" }
                                            )
                                        }
                                    >
                                        {data
                                            .nav
                                            .resources
                                            .columns
                                            .iter()
                                            .flat_map(|c| c.items.iter())
                                            .map(|item| {
                                                let target_href = local_href(&item.href);
                                                let external = is_external(&target_href);
                                                view! {
                                                    <a
                                                        class="mobile-sub-link"
                                                        href=target_href
                                                        target=if external { Some("_blank") } else { None }
                                                        rel=if external { Some("noopener noreferrer") } else { None }
                                                        on:click=move |_| mobile_open.set(false)
                                                    >
                                                        <span class="nav-panel-icon">
                                                            <img src=item.icon.clone() alt="" loading="eager" />
                                                        </span>
                                                        <span class="nav-panel-copy">
                                                            <span class="nav-panel-title">{item.title.clone()}</span>
                                                            <span class="nav-panel-desc">{item.description.clone()}</span>
                                                        </span>
                                                    </a>
                                                }
                                            })
                                            .collect_view()}
                                        <a
                                            class="mobile-featured"
                                            href=featured_href
                                            target=if featured_ext { Some("_blank") } else { None }
                                            rel=if featured_ext { Some("noopener noreferrer") } else { None }
                                            on:click=move |_| mobile_open.set(false)
                                        >
                                            <img
                                                src=data.nav.resources.featured.image.clone()
                                                alt=data.nav.resources.featured.image_alt.clone()
                                                loading="eager"
                                            />
                                            <span>{data.nav.resources.featured.title.clone()}</span>
                                        </a>
                                    </div>
                                </div>
                            }
                                .into_any()
                        },
                        _ => {
                            let label = link.label.clone();
                            let target_href = local_href(link.href.as_deref().unwrap_or_default());
                            let external = is_external(&target_href);
                            view! {
                                <div class="mobile-link-block">
                                    <a
                                        class="mobile-link"
                                        href=target_href
                                        target=if external { Some("_blank") } else { None }
                                        rel=if external { Some("noopener noreferrer") } else { None }
                                        on:click=move |_| mobile_open.set(false)
                                    >
                                        <span>{label}</span>
                                    </a>
                                </div>
                            }
                                .into_any()
                        }
                    })
                    .collect_view()}

                <div class="mobile-menu-actions">
                    <a
                        class="nav-signin nav-signin--mobile"
                        href=sign_in_href
                        target=if sign_in_ext { Some("_blank") } else { None }
                        rel=if sign_in_ext { Some("noopener noreferrer") } else { None }
                    >
                        {data.nav.actions.sign_in.label.clone()}
                    </a>
                    <a
                        class="nav-talk nav-talk--mobile"
                        href=talk_href
                        target=if talk_ext { Some("_blank") } else { None }
                        rel=if talk_ext { Some("noopener noreferrer") } else { None }
                        on:click=move |_| mobile_open.set(false)
                    >
                        {data.nav.actions.talk_to_us.label.clone()}
                    </a>
                </div>
            </div>
        </div>
    }
}
