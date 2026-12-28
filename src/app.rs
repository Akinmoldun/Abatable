use std::cell::Cell;
use std::rc::Rc;

use leptos::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;

use crate::components::footer::SiteFooter;
use crate::components::nav::SiteNav;
use crate::components::preloader::Preloader;
use crate::pages::{
    about_us::AboutUsPage,
    access_demand::AccessDemandPage,
    advisory::AdvisoryPage,
    article::ArticlePage,
    buyers::BuyersPage,
    contact_us::ContactUsPage,
    corsia::CorsiaPage,
    developers::DevelopersPage,
    due_diligence::DueDiligencePage,
    home::HomePage,
    intelligence::IntelligencePage,
    investors::InvestorsPage,
    login::LoginPage,
    newsletter_signup::NewsletterSignupPage,
    platform::PlatformPage,
    platform_plans::PlatformPlansPage,
    privacy_policy::PrivacyPolicyPage,
    procurement::ProcurementPage,
    resources::ResourcesPage,
    resources_blog::ResourcesBlogPage,
    resources_case_studies::ResourcesCaseStudiesPage,
    resources_reports::ResourcesReportsPage,
    resources_webinars_events::ResourcesWebinarsEventsPage,
    search::SearchPage,
    talk_to_us_about_your_net_zero_strategy::TalkToUsPage,
    terms_and_conditions::TermsAndConditionsPage,
    voluntary::VoluntaryPage,
};
use crate::utils::{
    install_router, invalidate_layout_cache, on_window_event_passive, viewport_height,
    viewport_width, window, Current,
};

#[component]
pub fn App() -> impl IntoView {
    let scroll = RwSignal::new(window().scroll_y().unwrap_or(0.0).max(0.0));
    let viewport = RwSignal::new((viewport_width(), viewport_height()));
    let frame_scheduled = Rc::new(Cell::new(false));
    let raf_cb = {
        let flag = frame_scheduled.clone();
        let cb = Closure::<dyn FnMut()>::new(move || {
            flag.set(false);
            let y = window().scroll_y().unwrap_or(0.0).max(0.0);
            if (y - scroll.get_untracked()).abs() > 0.5 {
                scroll.set(y);
            }
        });
        let func: js_sys::Function = cb.as_ref().unchecked_ref::<js_sys::Function>().clone();
        cb.forget();
        func
    };
    let schedule_scroll = {
        let frame_scheduled = frame_scheduled.clone();
        let raf_cb = raf_cb.clone();
        move || {
            if frame_scheduled.get() {
                return;
            }
            frame_scheduled.set(true);
            let _ = window().request_animation_frame(&raf_cb);
        }
    };
    let on_resize = {
        let schedule_scroll = schedule_scroll.clone();
        move || {
            let size = (viewport_width(), viewport_height());
            if viewport.get_untracked() != size {
                viewport.set(size);
            }
            invalidate_layout_cache();
            schedule_scroll();
        }
    };
    on_window_event_passive("scroll", schedule_scroll);
    on_window_event_passive("resize", on_resize);
    on_window_event_passive("load", move || invalidate_layout_cache());
    let current = Current();
    Effect::new(move |_| {
        let _ = current.get();
        invalidate_layout_cache();
        scroll.set(window().scroll_y().unwrap_or(0.0).max(0.0));
    });
    provide_context(scroll);
    provide_context(viewport);
    provide_context(current);
    install_router(&current);

    view! {
        <div id="top">
            <Preloader />
            <SiteNav />
            <main class="page-main">
                {move || {
                    let path = current.get();
                    let route = path.split('?').next().unwrap_or(&path).trim_end_matches('/');
                    match route {
                        "" => view! { <HomePage /> }.into_any(),
                        "/platform" => view! { <PlatformPage /> }.into_any(),
                        "/platform-plans" => view! { <PlatformPlansPage /> }.into_any(),
                        "/procurement" => view! { <ProcurementPage /> }.into_any(),
                        "/advisory" => view! { <AdvisoryPage /> }.into_any(),
                        "/due-diligence" => view! { <DueDiligencePage /> }.into_any(),
                        "/intelligence" => view! { <IntelligencePage /> }.into_any(),
                        "/access-demand" => view! { <AccessDemandPage /> }.into_any(),
                        "/voluntary" => view! { <VoluntaryPage /> }.into_any(),
                        "/corsia" => view! { <CorsiaPage /> }.into_any(),
                        "/buyers" => view! { <BuyersPage /> }.into_any(),
                        "/investors" => view! { <InvestorsPage /> }.into_any(),
                        "/developers" => view! { <DevelopersPage /> }.into_any(),
                        "/about-us" => view! { <AboutUsPage /> }.into_any(),
                        "/contact-us" => view! { <ContactUsPage /> }.into_any(),
                        "/newsletter-signup" => view! { <NewsletterSignupPage /> }.into_any(),
                        "/talk-to-us-about-your-net-zero-strategy" => view! { <TalkToUsPage /> }.into_any(),
                        "/resources" => view! { <ResourcesPage /> }.into_any(),
                        "/resources/reports" => view! { <ResourcesReportsPage /> }.into_any(),
                        "/resources/blog" => view! { <ResourcesBlogPage /> }.into_any(),
                        "/resources/webinars-events" => view! { <ResourcesWebinarsEventsPage /> }.into_any(),
                        "/resources/case-studies" => view! { <ResourcesCaseStudiesPage /> }.into_any(),
                        "/privacy-policy" => view! { <PrivacyPolicyPage /> }.into_any(),
                        "/terms-and-conditions" => view! { <TermsAndConditionsPage /> }.into_any(),
                        "/search" => view! { <SearchPage /> }.into_any(),
                        "/login" => view! { <LoginPage /> }.into_any(),
                        r if r.starts_with("/blog/")
                            || r.starts_with("/reports/")
                            || r.starts_with("/case-studies/")
                            || r.starts_with("/webinars-events/") =>
                        {
                            view! { <ArticlePage path=r.to_string() /> }.into_any()
                        }
                        _ => view! { <ResourcesPage /> }.into_any(),
                    }
                }}
            </main>
            <SiteFooter />
        </div>
    }
}
