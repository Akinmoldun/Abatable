use std::cell::RefCell;
use std::collections::HashMap;

use leptos::prelude::{on_cleanup, Effect, Get, RwSignal};
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{ScrollBehavior, ScrollToOptions};

pub use crate::data::page;
use crate::data::site;

/// Routes that exist inside this application. All abatable.com pages and sub-pages
/// are mapped locally so navigation never leaves the app.
pub const LOCAL_ROUTES: &[&str] = &[
    "",
    "platform",
    "platform-plans",
    "procurement",
    "advisory",
    "due-diligence",
    "intelligence",
    "access-demand",
    "voluntary",
    "corsia",
    "buyers",
    "investors",
    "developers",
    "about-us",
    "contact-us",
    "newsletter-signup",
    "talk-to-us-about-your-net-zero-strategy",
    "resources",
    "resources/reports",
    "resources/blog",
    "resources/webinars-events",
    "resources/case-studies",
    "blog",
    "reports",
    "case-studies",
    "webinars-events",
    "login",
    "privacy-policy",
    "terms-and-conditions",
    "search",
];

/// Map an abatable.com URL (including login/app/landing subdomains) to an
/// in-app path so clicking any link inside the site stays local.
pub fn local_href(href: &str) -> String {
    let h = href.trim();
    if h.is_empty() || h.starts_with('#') || h.starts_with("mailto:") || h.starts_with("tel:") {
        return h.to_string();
    }
    if h.starts_with("https://login.abatable.com/u/signup") {
        return "/login?mode=signup".to_string();
    }
    if h.starts_with("https://login.abatable.com") || h.starts_with("https://app.abatable.com") {
        return "/login".to_string();
    }
    if h.starts_with("https://landing.abatable.com") {
        return "/resources/reports".to_string();
    }
    for base in [
        "https://abatable.com",
        "https://www.abatable.com",
        "http://abatable.com",
        "http://www.abatable.com",
    ] {
        if let Some(rest) = h.strip_prefix(base) {
            let path = rest.strip_prefix('/').unwrap_or(rest);
            let (p, suffix) = split_suffix(path);
            let p = p.trim_end_matches('/');
            if p.is_empty() {
                return format!("/{suffix}");
            }
            if LOCAL_ROUTES.contains(&p)
                || LOCAL_ROUTES
                    .iter()
                    .any(|root| !root.is_empty() && p.starts_with(&format!("{root}/")))
            {
                return format!("/{p}{suffix}");
            }
            if p.starts_with("webinars/") {
                return "/resources/webinars-events".to_string();
            }
            if p.starts_with("market-intelligence") {
                return "/intelligence".to_string();
            }
            return "/resources".to_string();
        }
    }
    if h.starts_with('/') && !h.starts_with("//") && !h.starts_with("/assets/") {
        let path = &h[1..];
        let (p, suffix) = split_suffix(path);
        let p = p.trim_end_matches('/');
        if LOCAL_ROUTES.contains(&p)
            || LOCAL_ROUTES
                .iter()
                .any(|root| !root.is_empty() && p.starts_with(&format!("{root}/")))
        {
            return format!("/{p}{suffix}");
        }
    }
    h.to_string()
}

fn split_suffix(path: &str) -> (&str, &str) {
    match path.find(['?', '#']) {
        Some(i) => (&path[..i], &path[i..]),
        None => (path, ""),
    }
}

pub fn is_external(href: &str) -> bool {
    href.starts_with("http://") || href.starts_with("https://") || href.starts_with("mailto:")
}

pub fn current_path() -> String {
    let raw = window().location().pathname().unwrap_or_else(|_| "/".into());
    let trimmed = raw.trim_end_matches('/');
    if trimmed.is_empty() {
        "/".into()
    } else {
        trimmed.to_string()
    }
}

/// Returns pathname + search so query-string changes (like `/search?query=...`)
/// trigger reactive route updates.
pub fn current_url() -> String {
    let path = current_path();
    let search = window().location().search().unwrap_or_default();
    if search.is_empty() || search == "?" {
        path
    } else {
        format!("{path}{search}")
    }
}

pub fn set_path(current: &RwSignal<String>, value: String) {
    use leptos::prelude::Set;
    current.set(value);
}

thread_local! {
    static ROUTE: RwSignal<String> = RwSignal::new(current_url());
    static INTERVALS: RefCell<HashMap<i32, Closure<dyn FnMut()>>> = RefCell::new(HashMap::new());
}

/// The single routing signal used by the app.
#[allow(non_snake_case)]
pub fn Current() -> RwSignal<String> {
    ROUTE.with(|route| *route)
}

/// Opens the search results page with a query string.
pub fn navigate_to_search(term: &str, current: &RwSignal<String>) {
    let encoded = js_sys::encode_uri_component(term.trim())
        .as_string()
        .unwrap_or_default();
    let url = format!("/search?query={encoded}");
    if let Ok(history) = window().history() {
        let _ = history.push_state_with_url(&JsValue::NULL, "", Some(&url));
    }
    set_path(current, current_url());
    window().scroll_to_with_x_and_y(0.0, 0.0);
}

/// Reads a query parameter from the current URL.
pub fn query_param(name: &str) -> String {
    let search = window().location().search().unwrap_or_default();
    for pair in search.trim_start_matches('?').split('&') {
        if let Some((k, v)) = pair.split_once('=') {
            if k == name {
                let v = v.replace('+', " ");
                return js_sys::decode_uri_component(&v)
                    .ok()
                    .and_then(|s| s.as_string())
                    .unwrap_or(v);
            }
        }
    }
    String::new()
}

/// Title for the browser tab for the given URL.
/// Avoids deserializing `pages.json` / `articles.json` on routes that don't need them.
pub fn current_path_for_title(url: &str) -> String {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let current = path.trim_end_matches('/');
    let current = if current.is_empty() { "/" } else { current };
    if current == "/" {
        return site().title.clone();
    }
    if current == "/login" {
        return "Sign in | Abatable".to_string();
    }
    if current == "/search" {
        return "Search | Abatable".to_string();
    }
    if current.starts_with("/blog/")
        || current.starts_with("/reports/")
        || current.starts_with("/case-studies/")
        || current.starts_with("/webinars-events/")
    {
        if let Some(art) = crate::data::article(current) {
            return format!("{} | Abatable", art.title);
        }
        return site().title.clone();
    }
    if let Some(page) = page(current) {
        return page.title.clone();
    }
    site().title.clone()
}

/// Install in-app navigation for same-origin `<a href="/...">` links and the
/// browser back/forward buttons.
pub fn install_router(current: &RwSignal<String>) {
    // Keep the browser tab title in sync with the route.
    let title_target = *current;
    Effect::new(move |_| {
        let path = title_target.get();
        document().set_title(&current_path_for_title(&path));
    });

    // In-app navigation for same-origin `<a href="/...">` links.
    let click_target = *current;
    let click = Closure::<dyn FnMut(web_sys::Event)>::new(move |ev: web_sys::Event| {
        let Some(me) = ev.dyn_ref::<web_sys::MouseEvent>() else {
            return;
        };
        if me.default_prevented()
            || me.button() != 0
            || me.meta_key()
            || me.ctrl_key()
            || me.shift_key()
            || me.alt_key()
        {
            return;
        }
        let Some(el) = me.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) else {
            return;
        };
        let Ok(Some(anchor)) = el.closest("a[href]") else {
            return;
        };
        if anchor.has_attribute("target") || anchor.has_attribute("download") {
            return;
        }
        let href = anchor.get_attribute("href").unwrap_or_default();
        let target = local_href(&href);
        if !target.starts_with('/') || target.starts_with("//") {
            return;
        }
        me.prevent_default();
        if let Ok(history) = window().history() {
            let _ = history.push_state_with_url(&JsValue::NULL, "", Some(&target));
        }
        set_path(&click_target, current_url());
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    let _ = document().add_event_listener_with_callback("click", click.as_ref().unchecked_ref());
    click.forget();

    // Browser back/forward buttons.
    let pop_target = *current;
    let pop = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
        set_path(&pop_target, current_url());
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    let _ = window().add_event_listener_with_callback("popstate", pop.as_ref().unchecked_ref());
    pop.forget();
}

pub fn window() -> web_sys::Window {
    web_sys::window().expect("browser window")
}

pub fn document() -> web_sys::Document {
    window().document().expect("browser document")
}

pub fn viewport_width() -> f64 {
    window()
        .inner_width()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(1440.0)
}

pub fn viewport_height() -> f64 {
    window()
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(900.0)
}

pub fn is_mobile() -> bool {
    viewport_width() <= 991.0
}

thread_local! {
    static METRICS_CACHE: RefCell<HashMap<String, (f64, f64)>> = RefCell::new(HashMap::new());
    static LAYOUT_GEN: leptos::prelude::ArcRwSignal<u32> = leptos::prelude::ArcRwSignal::new(0);
}

/// Clears cached element positions and notifies scroll memos to re-read once.
pub fn invalidate_layout_cache() {
    METRICS_CACHE.with(|cache| cache.borrow_mut().clear());
    LAYOUT_GEN.with(|gen| {
        use leptos::prelude::Update;
        gen.update(|v| *v = v.wrapping_add(1));
    });
}

/// Returns the cached document top and height of the element with the given id.
/// Invalidated on resize, route change, and window load so scroll frames never
/// force synchronous layout recalculation.
pub fn doc_metrics(id: &str) -> (f64, f64) {
    LAYOUT_GEN.with(|gen| {
        let _ = gen.get();
    });
    if let Some(cached) = METRICS_CACHE.with(|cache| cache.borrow().get(id).copied()) {
        if cached.1 > 0.0 {
            return cached;
        }
    }
    let metrics = if let Some(el) = document().get_element_by_id(id) {
        let rect = el.get_bounding_client_rect();
        let top = rect.top() + window().scroll_y().unwrap_or(0.0);
        (top, rect.height())
    } else {
        (0.0, 0.0)
    };
    if metrics.1 > 0.0 {
        METRICS_CACHE.with(|cache| {
            cache.borrow_mut().insert(id.to_string(), metrics);
        });
    }
    metrics
}

/// Clamped 0..1 scroll progress through a pinned section.
pub fn pinned_progress(id: &str, scroll_y: f64, vh: f64) -> f64 {
    let (top, height) = doc_metrics(id);
    if height <= 0.0 {
        return 0.0;
    }
    let span = (height - vh).max(1.0);
    ((scroll_y - top) / span).clamp(0.0, 1.0)
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Smoothstep easing. Returns 0 below `start` and 1 above `end`.
pub fn smoothstep(start: f64, end: f64, value: f64) -> f64 {
    if (end - start).abs() < f64::EPSILON {
        return if value >= end { 1.0 } else { 0.0 };
    }
    let t = ((value - start) / (end - start)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn ease_out_cubic(t: f64) -> f64 {
    1.0 - (1.0 - t).powi(3)
}

/// Scrolls the window to an absolute Y position.
pub fn scroll_to_y(y: f64) {
    let opts = ScrollToOptions::new();
    opts.set_top(y.max(0.0));
    opts.set_behavior(if is_mobile() {
        ScrollBehavior::Auto
    } else {
        ScrollBehavior::Smooth
    });
    window().scroll_to_with_scroll_to_options(&opts);
}

pub fn on_window_event(event: &'static str, mut callback: impl FnMut() + 'static) {
    let closure = Closure::<dyn FnMut()>::new(move || callback());
    let _ = window().add_event_listener_with_callback(event, closure.as_ref().unchecked_ref());
    closure.forget();
}

pub fn on_window_event_passive(event: &'static str, mut callback: impl FnMut() + 'static) {
    let closure = Closure::<dyn FnMut()>::new(move || callback());
    let opts = web_sys::AddEventListenerOptions::new();
    opts.set_passive(true);
    let _ = window().add_event_listener_with_callback_and_add_event_listener_options(
        event,
        closure.as_ref().unchecked_ref(),
        &opts,
    );
    closure.forget();
}

/// Calls `callback` every `ms` milliseconds and clears the interval + frees
/// the closure automatically when the owning reactive component unmounts.
pub fn every<F: FnMut() + 'static>(ms: i32, mut callback: F) {
    let closure = Closure::<dyn FnMut()>::new(move || callback());
    let Ok(id) = window().set_interval_with_callback_and_timeout_and_arguments_0(
        closure.as_ref().unchecked_ref(),
        ms,
    ) else {
        return;
    };
    INTERVALS.with(|map| {
        map.borrow_mut().insert(id, closure);
    });
    on_cleanup(move || {
        window().clear_interval_with_handle(id);
        INTERVALS.with(|map| {
            map.borrow_mut().remove(&id);
        });
    });
}

pub fn lock_body_scroll(locked: bool) {
    if let Some(body) = document().body() {
        let style = body.style();
        if locked {
            let _ = style.set_property("overflow", "hidden");
        } else {
            let _ = style.remove_property("overflow");
        }
    }
}
