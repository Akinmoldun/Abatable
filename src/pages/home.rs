use leptos::prelude::*;

use crate::components::cta::CtaSection;
use crate::components::hero::HeroSection;
use crate::components::masked_banner::MaskedBanner;
use crate::components::platform::PlatformSection;
use crate::components::resources::ResourcesSection;
use crate::components::results::ResultsSection;
use crate::components::reviews::ReviewsSection;
use crate::components::steps::StepsSection;
use crate::components::tilt::TiltSection;
use crate::components::trusted::TrustedSection;

#[component]
pub fn HomePage() -> impl IntoView {
    view! {
        <HeroSection />
        <TrustedSection />
        <MaskedBanner />
        <StepsSection />
        <PlatformSection />
        <TiltSection />
        <ResultsSection />
        <ReviewsSection />
        <ResourcesSection />
        <CtaSection />
    }
}
