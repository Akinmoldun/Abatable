use leptos::prelude::*;

use crate::components::button::ActionButton;
use crate::components::icons::{PauseIcon, PlayTriangle};
use crate::data::home;

#[component]
pub fn PlatformSection() -> impl IntoView {
    let data = home();
    let platform = &data.platform;

    let video_ref = NodeRef::<leptos::html::Video>::new();
    let started = RwSignal::new(false);
    let playing = RwSignal::new(false);

    let toggle_play = move |_| {
        if let Some(video) = video_ref.get_untracked() {
            if playing.get_untracked() {
                let _ = video.pause();
                playing.set(false);
            } else {
                if video.ready_state() == 0 {
                    video.load();
                }
                let _ = video.play();
                playing.set(true);
                started.set(true);
            }
        } else {
            started.set(true);
            playing.set(true);
        }
    };

    view! {
        <section id="platform" class="platform-section">
            <div class="platform-bg" aria-hidden="true">
                <img
                    class="platform-bg-img"
                    src="/assets/images/bg/mountains-view.avif"
                    alt=""
                    loading="lazy"
                />
                <div class="platform-bg-overlay"></div>
            </div>

            <div class="platform-inner">
                <div class="platform-intro">
                    <div class="platform-intro-left">
                        <h2 class="platform-heading">{platform.heading.clone()}</h2>
                    </div>
                    <div class="platform-intro-right">
                        <p class="platform-copy">{platform.paragraph.clone()}</p>
                        <ActionButton
                            label=platform.button.label.clone()
                            href=platform.button.href.clone()
                            class="platform-cta"
                        />
                    </div>
                </div>

                <div class="platform-divider" aria-hidden="true">
                    <span class="frame-square frame-square--left"></span>
                    <span class="frame-square frame-square--right"></span>
                </div>

                <div class="platform-reel-block">
                    <div class="platform-reel">
                        <video
                            node_ref=video_ref
                            src=platform.video.clone()
                            class=move || {
                                format!("platform-video {}", if started.get() { "is-started" } else { "" })
                            }
                            preload="metadata"
                            muted=true
                            loop=true
                            playsinline=true
                            poster=platform.poster.clone()
                            on:click=toggle_play
                        ></video>
                        <img
                            class=move || {
                                format!(
                                    "platform-poster {}",
                                    if started.get() { "is-hidden" } else { "" }
                                )
                            }
                            src=platform.poster.clone()
                            alt=platform.poster_alt.clone()
                            loading="eager"
                        />
                        <button
                            type="button"
                            class=move || {
                                format!(
                                    "player-big {}",
                                    if started.get() { "is-hidden" } else { "" }
                                )
                            }
                            aria-label="Play the Abatable platform reel"
                            on:click=toggle_play
                        >
                            <PlayTriangle class="player-big-icon" />
                        </button>
                        <button
                            type="button"
                            class=move || {
                                format!(
                                    "player-toggle {}",
                                    if started.get() { "is-visible" } else { "" }
                                )
                            }
                            aria-label=move || if playing.get() { "Pause reel" } else { "Play reel" }
                            on:click=toggle_play
                        >
                            {move || {
                                if playing.get() {
                                    view! { <PauseIcon /> }.into_any()
                                } else {
                                    view! { <PlayTriangle /> }.into_any()
                                }
                            }}
                        </button>
                    </div>
                </div>
            </div>
        </section>
    }
}
