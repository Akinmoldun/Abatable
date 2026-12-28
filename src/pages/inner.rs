use leptos::prelude::*;
use wasm_bindgen::JsCast;

use crate::components::icons::{ArrowLeft, ArrowRight, PauseIcon, PlayTriangle};
use crate::data::Block;
use crate::utils::{every, is_external, local_href, navigate_to_search};

// ---------------------------------------------------------------------------
// Shared sub-parts
// ---------------------------------------------------------------------------

fn link_target(href: &str) -> (String, Option<&'static str>, Option<&'static str>) {
    let target_href = local_href(href);
    if is_external(&target_href) {
        (target_href, Some("_blank"), Some("noopener noreferrer"))
    } else {
        (target_href, None, None)
    }
}

#[component]
fn LinkButton(label: String, href: String, #[prop(optional, into)] class: String) -> impl IntoView {
    let (target_href, target, rel) = link_target(&href);
    let cls = if class.is_empty() {
        "btn-main".to_string()
    } else {
        format!("btn-main {class}")
    };
    view! {
        <a class=cls href=target_href target=target rel=rel>
            <span>{label}</span>
        </a>
    }
}

#[component]
fn AutoVideo(
    src: String,
    poster: String,
    label: String,
    #[prop(optional)] active: Option<Memo<bool>>,
) -> impl IntoView {
    let video_ref = NodeRef::<leptos::html::Video>::new();
    Effect::new(move |_| {
        if let Some(video) = video_ref.get() {
            video.set_muted(true);
            let _ = video.set_attribute("muted", "");
            let _ = video.set_attribute("playsinline", "");
            let should_play = active.map(|sig| sig.get()).unwrap_or(true);
            if should_play {
                if video.ready_state() == 0 {
                    video.load();
                }
                let _ = video.play();
            } else {
                let _ = video.pause();
            }
        }
    });
    view! {
        <video
            node_ref=video_ref
            src=src
            muted=true
            loop=true
            playsinline=true
            preload="metadata"
            poster=poster
            aria-label=label
        ></video>
    }
}

/// Click-to-play video with poster frame and friendly fallback if a large
/// remote stream cannot be loaded.
#[component]
fn ClickToPlayVideo(src: String, poster: String, label: String) -> impl IntoView {
    let video_ref = NodeRef::<leptos::html::Video>::new();
    let started = RwSignal::new(false);
    let playing = RwSignal::new(false);
    let failed = RwSignal::new(false);

    let toggle = move |_| {
        if failed.get_untracked() {
            return;
        }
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

    let poster_img = poster.clone();

    view! {
        <div class="inner-video-player">
            <video
                node_ref=video_ref
                src=src.clone()
                class=move || format!("platform-video {}", if started.get() { "is-started" } else { "" })
                preload="none"
                muted=true
                loop=true
                playsinline=true
                poster=poster
                aria-label=label.clone()
                on:click=toggle
                on:error=move |_| {
                    failed.set(true);
                    playing.set(false);
                }
            ></video>
            {if !poster_img.is_empty() {
                view! {
                    <img
                        class=move || format!("platform-poster {}", if started.get() && !failed.get() { "is-hidden" } else { "" })
                        src=poster_img
                        alt=label.clone()
                        loading="eager"
                    />
                }.into_any()
            } else {
                ().into_any()
            }}
            {move || {
                if failed.get() {
                    let fallback_url = src.clone();
                    view! {
                        <div class="inner-video-fallback">
                            <p>"Video stream is unavailable in this browser preview."</p>
                            <a class="btn-main" href=fallback_url target="_blank" rel="noopener noreferrer">
                                <span>"Open video directly"</span>
                            </a>
                        </div>
                    }.into_any()
                } else {
                    ().into_any()
                }
            }}
            <button
                type="button"
                class=move || format!("player-big {}", if started.get() || failed.get() { "is-hidden" } else { "" })
                aria-label=format!("Play {}", label)
                on:click=toggle
            >
                <PlayTriangle class="player-big-icon" />
            </button>
            <button
                type="button"
                class=move || format!("player-toggle {}", if started.get() && !failed.get() { "is-visible" } else { "" })
                aria-label=move || if playing.get() { "Pause video" } else { "Play video" }
                on:click=toggle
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
    }
}

/// The search field shared by the resource banner and the results page.
#[component]
pub fn SearchBox(
    placeholder: String,
    #[prop(optional, into)] initial_value: String,
    on_submit: impl Fn(String) + 'static + Send + Sync,
) -> impl IntoView {
    let (value, set_value) = signal(initial_value);
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        on_submit(value.get_untracked());
    };
    view! {
        <form class="search-field" on:submit=submit role="search">
            <input
                class="search-input"
                type="search"
                name="query"
                placeholder=placeholder
                prop:value=value
                on:input=move |ev| {
                    let v = ev
                        .target()
                        .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                        .map(|i| i.value())
                        .unwrap_or_default();
                    set_value.set(v);
                }
                aria-label="Search Abatable"
            />
            <button class="search-button" type="submit" aria-label="Search">
                <span>"Search"</span>
            </button>
        </form>
    }
}

// ---------------------------------------------------------------------------
// Logos strip
// ---------------------------------------------------------------------------

#[component]
fn LogosStrip(block: Block) -> impl IntoView {
    let items: Vec<_> = block.logos.iter().take(10).cloned().collect();
    let heading = block.heading.clone();
    view! {
        <section class="inner-logos">
            <div class="container">
                <h2 class="inner-logos-title">{heading}</h2>
                <div class="inner-logos-grid">
                    {items
                        .into_iter()
                        .map(|item| {
                            let logo_src = if item.image.is_empty() {
                                item.src.clone()
                            } else {
                                item.image.clone()
                            };
                            view! {
                                <div class="inner-logo-cell">
                                    {if !logo_src.is_empty() {
                                        view! { <img src=logo_src alt=item.alt.clone() loading="lazy" /> }.into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

// ---------------------------------------------------------------------------
// Tabbed section
// ---------------------------------------------------------------------------

#[component]
fn TabsBlock(block: Block) -> impl IntoView {
    let tabs = block.tabs.clone();
    let count = tabs.len().max(1);
    let (active, set_active) = signal(0usize);
    let paused = RwSignal::new(false);
    every(6500, move || {
        if !paused.get_untracked() {
            set_active.update(|index| *index = (*index + 1) % count);
        }
    });

    let heading = block.heading.clone();
    let eyebrow = block.eyebrow.clone();
    let paragraph = block.paragraph.clone();
    let tabs_class = if block.theme == "dark" {
        "inner-tabs inner-tabs--dark"
    } else {
        "inner-tabs"
    };

    view! {
        <section class=tabs_class>
            <div class="container">
                <div class="inner-tabs-head">
                    {if !eyebrow.is_empty() {
                        view! { <div class="inner-eyebrow">{eyebrow}</div> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    <h2 class="inner-section-title">{heading}</h2>
                    {if !paragraph.is_empty() {
                        view! { <p class="inner-paragraph">{paragraph}</p> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    {block.button.as_ref().map(|btn| view! {
                        <LinkButton label=btn.label.clone() href=btn.href.clone() />
                    })}
                </div>

                <div class="inner-tabs-tabs" role="tablist">
                    {tabs
                        .iter()
                        .enumerate()
                        .map(|(index, tab)| {
                            let label = tab.label.clone();
                            view! {
                                <button
                                    type="button"
                                    role="tab"
                                    class=move || format!("inner-tab {}", if index == active.get() { "is-active" } else { "" })
                                    aria-selected=move || if index == active.get() { "true" } else { "false" }
                                    on:click=move |_| {
                                        set_active.set(index);
                                        paused.set(true);
                                    }
                                >
                                    {label}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>

                <div class="inner-tab-panel">
                    {tabs
                        .into_iter()
                        .enumerate()
                        .map(|(index, tab)| {
                            let is_active = Memo::new(move |_| active.get() == index);
                            view! {
                                <div
                                    class="inner-tab-body"
                                    style=move || format!("display:{}", if is_active.get() { "block" } else { "none" })
                                    role="tabpanel"
                                >
                                    <div class="inner-tab-grid">
                                        <div class="inner-tab-text">
                                            {if !tab.eyebrow.is_empty() {
                                                view! { <div class="inner-eyebrow">{tab.eyebrow.clone()}</div> }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                            {if !tab.title.is_empty() {
                                                view! { <h3 class="inner-tab-title">{tab.title.clone()}</h3> }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                            {if !tab.body.is_empty() {
                                                view! { <p class="inner-tab-copy">{tab.body.clone()}</p> }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                            {tab
                                                .paragraphs
                                                .into_iter()
                                                .map(|p| view! { <p class="inner-tab-copy">{p}</p> })
                                                .collect_view()}
                                            {if !tab.note_title.is_empty() || !tab.note.is_empty() {
                                                view! {
                                                    <div class="inner-tab-note">
                                                        {if !tab.note_title.is_empty() {
                                                            view! { <div class="inner-tab-note-title">{tab.note_title.clone()}</div> }.into_any()
                                                        } else {
                                                            ().into_any()
                                                        }}
                                                        {if !tab.note.is_empty() {
                                                            view! { <p class="inner-tab-note-body">{tab.note.clone()}</p> }.into_any()
                                                        } else {
                                                            ().into_any()
                                                        }}
                                                    </div>
                                                }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                            {if !tab.bullets.is_empty() {
                                                view! {
                                                    <ul class="inner-tab-bullets">
                                                        {tab.bullets.into_iter().map(|b| view! { <li>{b}</li> }).collect_view()}
                                                    </ul>
                                                }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                            {tab.button.as_ref().map(|btn| view! {
                                                <LinkButton label=btn.label.clone() href=btn.href.clone() />
                                            })}
                                        </div>
                                        <div class="inner-tab-visual">
                                            {if !tab.video.is_empty() {
                                                view! {
                                                    <AutoVideo
                                                        src=tab.video.clone()
                                                        poster=tab.poster.clone()
                                                        label=tab.title.clone()
                                                        active=is_active
                                                    />
                                                }.into_any()
                                            } else if !tab.image.is_empty() {
                                                view! { <img src=tab.image.clone() alt=tab.image_alt.clone() loading="lazy" /> }.into_any()
                                            } else {
                                                ().into_any()
                                            }}
                                        </div>
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

#[component]
fn StackBlock(block: Block) -> impl IntoView {
    let eyebrow = block.eyebrow.clone();
    let heading = block.heading.clone();
    let paragraph = block.paragraph.clone();
    let items = block.items.clone();
    let count = items.len();

    view! {
        <section class="inner-stack">
            <div class="container">
                <div class="inner-stack-head">
                    {if !eyebrow.is_empty() {
                        view! { <div class="inner-eyebrow">{eyebrow}</div> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    <h2 class="inner-section-title">{heading}</h2>
                    {if !paragraph.is_empty() {
                        view! { <p class="inner-paragraph">{paragraph}</p> }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>
                <div class="inner-stack-cards">
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(index, item)| {
                            let cls = if index == 0 {
                                "inner-stack-card is-first"
                            } else {
                                "inner-stack-card"
                            };
                            view! {
                                <div class=cls>
                                    <div class="inner-stack-card-top">
                                        <span class="inner-stack-index">{format!("{}/{}", index + 1, count)}</span>
                                        <h3 class="inner-stack-title">{item.heading}</h3>
                                    </div>
                                    <div class="inner-stack-body">{item.body}</div>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

// ---------------------------------------------------------------------------
// Statistics strip
// ---------------------------------------------------------------------------

#[component]
fn StatsBlock(block: Block) -> impl IntoView {
    let items = block.items.clone();
    let image = block.image.clone();
    view! {
        <section class="inner-stats">
            {if !image.is_empty() {
                view! {
                    <div class="inner-stats-bg" aria-hidden="true">
                        <img src=image alt="" loading="lazy" />
                        <div class="inner-stats-veil"></div>
                    </div>
                }.into_any()
            } else {
                ().into_any()
            }}
            <div class="container">
                <div class="inner-stats-grid">
                    {items
                        .into_iter()
                        .map(|item| view! {
                            <div class="inner-stat">
                                <div class="inner-stat-value">{item.value}</div>
                                <div class="inner-stat-label">{item.body}</div>
                            </div>
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

// ---------------------------------------------------------------------------
// Case story with a horizontal slide track
// ---------------------------------------------------------------------------

#[component]
fn StoryBlock(block: Block) -> impl IntoView {
    let eyebrow = block.eyebrow.clone();
    let heading = block.heading.clone();
    let paragraphs = block.paragraphs.clone();
    let images = block.images.clone();
    let services_title = block.services_title.clone();
    let services = block.services.clone();
    let outro = block.outro.clone();
    let has_images = !images.is_empty();
    let count = images.len().max(1);
    let (index, set_index) = signal(0usize);
    let paused = RwSignal::new(false);

    if images.len() > 1 {
        every(5200, move || {
            if !paused.get_untracked() {
                set_index.update(|value| *value = (*value + 1) % count);
            }
        });
    }

    let previous = move |_| {
        paused.set(true);
        set_index.update(|value| *value = (*value + count - 1) % count);
    };
    let next = move |_| {
        paused.set(true);
        set_index.update(|value| *value = (*value + 1) % count);
    };

    view! {
        <section class="inner-story">
            <div class="container inner-story-static">
                <div class="inner-story-copy">
                    {if !eyebrow.is_empty() {
                        view! { <div class="inner-eyebrow">{eyebrow}</div> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    <h2 class="inner-story-title">{heading}</h2>
                    {paragraphs.into_iter().map(|p| view! { <p>{p}</p> }).collect_view()}
                    {if !block.subheading.is_empty() {
                        view! { <h3 class="inner-story-sub">{block.subheading.clone()}</h3> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    {if !block.caption.is_empty() {
                        view! { <p class="inner-story-caption">{block.caption.clone()}</p> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    {if !services_title.is_empty() || !services.is_empty() || outro.is_some() {
                        view! {
                            <div class="inner-story-meta">
                                {if !services_title.is_empty() || !services.is_empty() {
                                    view! {
                                        <div class="inner-story-card">
                                            <h3>{services_title}</h3>
                                            <ul>
                                                {services.into_iter().map(|s| view! { <li>{s}</li> }).collect_view()}
                                            </ul>
                                        </div>
                                    }.into_any()
                                } else {
                                    ().into_any()
                                }}
                                {outro.as_ref().map(|out| view! {
                                    <div class="inner-story-card inner-story-card--outro">
                                        <h3>{out.heading.clone()}</h3>
                                        {out.button.as_ref().map(|btn| view! {
                                            <LinkButton label=btn.label.clone() href=btn.href.clone() />
                                        })}
                                    </div>
                                })}
                            </div>
                        }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>
            </div>
            {if has_images {
                let show_controls = images.len() > 1;
                view! {
                    <div class="container">
                        <div class="inner-story-track-viewport">
                            <div
                                class="inner-story-track"
                                style=move || format!("transform: translateX(-{:.2}%)", index.get() as f64 * 100.0)
                            >
                                {images
                                    .into_iter()
                                    .map(|img| view! {
                                        <div class="inner-story-slide">
                                            <img src=img.image alt=img.alt loading="lazy" />
                                        </div>
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                        {if show_controls {
                            view! {
                                <div class="inner-story-controls">
                                    <button type="button" class="inner-review-btn" aria-label="Previous slide" on:click=previous>
                                        <ArrowLeft />
                                    </button>
                                    <button type="button" class="inner-review-btn" aria-label="Next slide" on:click=next>
                                        <ArrowRight />
                                    </button>
                                </div>
                            }.into_any()
                        } else {
                            ().into_any()
                        }}
                    </div>
                }.into_any()
            } else {
                ().into_any()
            }}
        </section>
    }
}

// ---------------------------------------------------------------------------
// Team cards
// ---------------------------------------------------------------------------

#[component]
fn TeamBlock(block: Block) -> impl IntoView {
    let eyebrow = block.eyebrow.clone();
    let heading = block.heading.clone();
    let paragraph = block.paragraph.clone();
    let items = block.items.clone();
    view! {
        <section class="inner-team">
            <div class="container">
                <div class="inner-team-head">
                    {if !eyebrow.is_empty() {
                        view! { <div class="inner-eyebrow">{eyebrow}</div> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    {if !heading.is_empty() {
                        view! { <h2 class="inner-section-title">{heading}</h2> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    {if !paragraph.is_empty() {
                        view! { <p class="inner-paragraph">{paragraph}</p> }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>
                <div class="inner-team-grid">
                    {items
                        .into_iter()
                        .map(|item| {
                            let link_info = if !item.link.is_empty() {
                                Some(link_target(&item.link))
                            } else {
                                None
                            };
                            view! {
                                <div class="inner-team-card">
                                    <div class="inner-team-image">
                                        <img src=item.image alt=item.image_alt loading="lazy" />
                                    </div>
                                    <div class="inner-team-meta">
                                        {if let Some((href, target, rel)) = link_info {
                                            view! {
                                                <a class="inner-team-link" href=href target=target rel=rel>
                                                    <span class="inner-team-name">{item.title}</span>
                                                </a>
                                            }.into_any()
                                        } else {
                                            view! { <span class="inner-team-name">{item.title}</span> }.into_any()
                                        }}
                                        <span class="inner-team-role">{item.subtitle}</span>
                                    </div>
                                    <p class="inner-team-bio">{item.bio}</p>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

#[component]
fn ReviewsBlock(block: Block) -> impl IntoView {
    let items = block.items.clone();
    let count = items.len().max(1);
    let (index, set_index) = signal(0usize);
    let paused = RwSignal::new(false);
    let previous = move |_| {
        paused.set(true);
        set_index.update(|value| *value = (*value + count - 1) % count);
    };
    let next = move |_| {
        paused.set(true);
        set_index.update(|value| *value = (*value + 1) % count);
    };
    if items.len() > 1 {
        every(7000, move || {
            if !paused.get_untracked() {
                set_index.update(|value| *value = (*value + 1) % count);
            }
        });
    }

    let show_controls = items.len() > 1;
    view! {
        <section class="inner-reviews">
            <div class="container">
                <div class="inner-reviews-stage">
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            let link_info = if !item.link.is_empty() {
                                Some(link_target(&item.link))
                            } else {
                                None
                            };
                            view! {
                                <article
                                    class="inner-review"
                                    style=move || format!("display:{}", if i == index.get() { "flex" } else { "none" })
                                >
                                    <div class="inner-review-label">{item.label}</div>
                                    <blockquote class="inner-review-quote">{item.quote}</blockquote>
                                    {link_info.map(|(href, target, rel)| view! {
                                        <a class="inner-review-link" href=href target=target rel=rel>
                                            {item.link_label}
                                        </a>
                                    })}
                                </article>
                            }
                        })
                        .collect_view()}
                </div>
                {if show_controls {
                    view! {
                        <div class="inner-reviews-controls">
                            <button type="button" class="inner-review-btn" aria-label="Previous testimonial" on:click=previous>
                                <ArrowLeft />
                            </button>
                            <button type="button" class="inner-review-btn" aria-label="Next testimonial" on:click=next>
                                <ArrowRight />
                            </button>
                        </div>
                    }.into_any()
                } else {
                    ().into_any()
                }}
            </div>
        </section>
    }
}

#[component]
fn ResourceCards(block: Block) -> impl IntoView {
    let heading = block.heading.clone();
    let button = block.button.clone();
    let cards = StoredValue::new(block.cards.clone());
    let categories = block.categories.clone();
    let is_listing = block.kind == "listing" || !categories.is_empty();
    let section_class = if block.kind == "featured" {
        "inner-resources inner-resources--featured"
    } else {
        "inner-resources"
    };

    let selected_cat = RwSignal::new(String::new());
    let filter_query = RwSignal::new(String::new());

    let filtered_cards = Memo::new(move |_| {
        let cat = selected_cat.get().to_lowercase();
        let q = filter_query.get().trim().to_lowercase();
        cards.with_value(|all| {
            all.iter()
                .filter(|card| {
                    let cat_ok = cat.is_empty() || card.category.to_lowercase() == cat;
                    let q_ok = q.is_empty()
                        || card.title.to_lowercase().contains(&q)
                        || card.category.to_lowercase().contains(&q)
                        || card.date.to_lowercase().contains(&q);
                    cat_ok && q_ok
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });

    view! {
        <section class=section_class>
            <div class="container">
                <div class="inner-resources-head">
                    <h2 class="inner-section-title">{heading}</h2>
                </div>

                {if is_listing {
                    view! {
                        <div class="inner-resources-layout--filtered">
                            <aside class="inner-resources-sidebar">
                                <div class="inner-filter-group">
                                    <label class="inner-filter-label" for="resource-filter-input">"Search"</label>
                                    <input
                                        id="resource-filter-input"
                                        class="inner-filter-input"
                                        type="search"
                                        placeholder="What do you want to explore?"
                                        prop:value=filter_query
                                        on:input=move |ev| {
                                            let v = ev
                                                .target()
                                                .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
                                                .map(|i| i.value())
                                                .unwrap_or_default();
                                            filter_query.set(v);
                                        }
                                    />
                                </div>
                                {if !categories.is_empty() {
                                    view! {
                                        <div class="inner-filter-group">
                                            <div class="inner-filter-label">"Category"</div>
                                            <div class="inner-categories">
                                                <button
                                                    type="button"
                                                    class=move || format!("inner-category {}", if selected_cat.get().is_empty() { "is-active" } else { "" })
                                                    on:click=move |_| selected_cat.set(String::new())
                                                >
                                                    "All"
                                                </button>
                                                {categories
                                                    .into_iter()
                                                    .map(|c| {
                                                        let c_click = c.clone();
                                                        let c_active = c.clone();
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class=move || format!("inner-category {}", if selected_cat.get() == c_active { "is-active" } else { "" })
                                                                on:click=move |_| {
                                                                    if selected_cat.get_untracked() == c_click {
                                                                        selected_cat.set(String::new());
                                                                    } else {
                                                                        selected_cat.set(c_click.clone());
                                                                    }
                                                                }
                                                            >
                                                                {c}
                                                            </button>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        </div>
                                    }.into_any()
                                } else {
                                    ().into_any()
                                }}
                            </aside>

                            <div class="inner-resources-main">
                                {move || {
                                    let items = filtered_cards.get();
                                    if items.is_empty() {
                                        view! {
                                            <div class="inner-resources-empty">
                                                <p>"No matching resources found."</p>
                                                <button
                                                    type="button"
                                                    class="inner-category is-active"
                                                    on:click=move |_| {
                                                        selected_cat.set(String::new());
                                                        filter_query.set(String::new());
                                                    }
                                                >
                                                    "Clear filters"
                                                </button>
                                            </div>
                                        }.into_any()
                                    } else {
                                        view! {
                                            <div class="inner-resources-grid">
                                                {items
                                                    .into_iter()
                                                    .map(|card| {
                                                        let (href, target, rel) = link_target(&card.href);
                                                        view! {
                                                            <a class="inner-resource-card" href=href target=target rel=rel>
                                                                <div class="inner-resource-media">
                                                                    <img src=card.image alt=card.image_alt loading="lazy" />
                                                                </div>
                                                                <div class="inner-resource-body">
                                                                    <h3 class="inner-resource-title">{card.title}</h3>
                                                                    <div class="inner-resource-details">
                                                                        {if !card.category.is_empty() {
                                                                            view! { <span class="inner-resource-tag">{card.category}</span> }.into_any()
                                                                        } else {
                                                                            ().into_any()
                                                                        }}
                                                                        {if !card.date.is_empty() {
                                                                            view! { <span class="inner-resource-date">{card.date}</span> }.into_any()
                                                                        } else {
                                                                            ().into_any()
                                                                        }}
                                                                    </div>
                                                                </div>
                                                            </a>
                                                        }
                                                    })
                                                    .collect_view()}
                                            </div>
                                        }.into_any()
                                    }
                                }}
                            </div>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="inner-resources-grid">
                            {cards
                                .get_value()
                                .into_iter()
                                .map(|card| {
                                    let (href, target, rel) = link_target(&card.href);
                                    view! {
                                        <a class="inner-resource-card" href=href target=target rel=rel>
                                            <div class="inner-resource-media">
                                                <img src=card.image alt=card.image_alt loading="lazy" />
                                            </div>
                                            <div class="inner-resource-body">
                                                <h3 class="inner-resource-title">{card.title}</h3>
                                                <div class="inner-resource-details">
                                                    {if !card.category.is_empty() {
                                                        view! { <span class="inner-resource-tag">{card.category}</span> }.into_any()
                                                    } else {
                                                        ().into_any()
                                                    }}
                                                    {if !card.date.is_empty() {
                                                        view! { <span class="inner-resource-date">{card.date}</span> }.into_any()
                                                    } else {
                                                        ().into_any()
                                                    }}
                                                </div>
                                            </div>
                                        </a>
                                    }
                                })
                                .collect_view()}
                        </div>
                    }.into_any()
                }}

                {button.as_ref().map(|btn| view! {
                    <div class="inner-resources-more">
                        <LinkButton label=btn.label.clone() href=btn.href.clone() />
                    </div>
                })}
            </div>
        </section>
    }
}

// ---------------------------------------------------------------------------
// FAQ accordion
// ---------------------------------------------------------------------------

#[component]
fn FaqBlock(block: Block) -> impl IntoView {
    let heading = block.heading.clone();
    let items = block.items.clone();
    let (open, set_open) = signal(0usize);

    view! {
        <section class="inner-faqs">
            <div class="container inner-faqs-layout">
                <div class="inner-faqs-side">
                    <h2 class="inner-section-title">{heading}</h2>
                </div>
                <div class="inner-accordion">
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            view! {
                                <div class=move || format!("inner-accordion-item {}", if open.get() == i { "is-open" } else { "" })>
                                    <button
                                        type="button"
                                        class="inner-accordion-trigger"
                                        aria-expanded=move || if open.get() == i { "true" } else { "false" }
                                        on:click=move |_| {
                                            let currently_open = open.get_untracked() == i;
                                            set_open.set(if currently_open { usize::MAX } else { i });
                                        }
                                    >
                                        <span>{item.q}</span>
                                        <span class="inner-accordion-icon" aria-hidden="true">
                                            {move || if open.get() == i { "−" } else { "+" }}
                                        </span>
                                    </button>
                                    <div class="inner-accordion-body" hidden=move || open.get() != i>
                                        {item.a}
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

// ---------------------------------------------------------------------------
// Final call to action with a contact form
// ---------------------------------------------------------------------------

#[component]
fn CtaBlock(block: Block) -> impl IntoView {
    let heading = block.heading.clone();
    let paragraph = block.paragraph.clone();
    let image = block.image.clone();
    let form = block.form;
    let button = block.button.clone();

    let (sent, set_sent) = signal(false);
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        set_sent.set(true);
    };

    view! {
        <section class="inner-cta">
            {if !image.is_empty() {
                view! {
                    <div class="inner-cta-bg" aria-hidden="true">
                        <img src=image alt="" loading="lazy" />
                        <div class="inner-cta-veil"></div>
                    </div>
                }.into_any()
            } else {
                ().into_any()
            }}
            <div class="container inner-cta-frame">
                <div class="inner-cta-content">
                    <h2 class="inner-cta-title">{heading}</h2>
                    {if !paragraph.is_empty() {
                        view! { <p class="inner-cta-text">{paragraph}</p> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    {if form {
                        view! {
                            {move || {
                                if sent.get() {
                                    view! {
                                        <div class="inner-form-done">
                                            <p><strong>"Thank you."</strong>" Your message has been received."</p>
                                            <button type="button" class="btn-main" on:click=move |_| set_sent.set(false)>
                                                <span>"Send another message"</span>
                                            </button>
                                        </div>
                                    }.into_any()
                                } else {
                                    view! {
                                        <form class="inner-cta-form" on:submit=submit>
                                            <label>
                                                <span>"Name"</span>
                                                <input type="text" name="name" autocomplete="name" required />
                                            </label>
                                            <label>
                                                <span>"Email"</span>
                                                <input type="email" name="email" autocomplete="email" required />
                                            </label>
                                            <label>
                                                <span>"Company"</span>
                                                <input type="text" name="company" autocomplete="organization" />
                                            </label>
                                            <label>
                                                <span>"Message"</span>
                                                <textarea name="message" rows="3" required></textarea>
                                            </label>
                                            <button type="submit" class="btn-main"><span>"Send message"</span></button>
                                        </form>
                                    }.into_any()
                                }
                            }}
                        }.into_any()
                    } else {
                        button
                            .as_ref()
                            .map(|btn| view! { <LinkButton label=btn.label.clone() href=btn.href.clone() /> })
                            .into_any()
                    }}
                </div>
            </div>
        </section>
    }
}

// ---------------------------------------------------------------------------
// Extra block types: flip cards, comparison tables, feature lists, cards,
// split media, contact forms, legal text and embedded media.
// ---------------------------------------------------------------------------

#[component]
fn FlipBlock(block: Block) -> impl IntoView {
    let mut lines = block.lines.clone();
    let first = if lines.is_empty() {
        None
    } else {
        Some(lines.remove(0))
    };
    let paragraph = block.paragraph.clone();
    let image = block.image.clone();
    let image_alt = block.image_alt.clone();

    view! {
        <section class="inner-flip">
            <div class="container">
                <div class="inner-flip-inner">
                    {first.map(|line| view! { <h2 class="inner-flip-line">{line}</h2> })}
                    {if !image.is_empty() {
                        view! { <img class="inner-flip-image" src=image alt=image_alt loading="eager" /> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    {lines.into_iter().map(|line| view! { <h2 class="inner-flip-line">{line}</h2> }).collect_view()}
                    {if !paragraph.is_empty() {
                        view! { <p class="inner-flip-copy">{paragraph}</p> }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>
            </div>
        </section>
    }
}

#[component]
fn CompareBlock(block: Block) -> impl IntoView {
    let columns = block.columns.clone();
    let rows = block.rows.clone();
    let button = block.button.clone();

    view! {
        <section class="inner-compare">
            <div class="container">
                <h2 class="inner-section-title">{block.heading.clone()}</h2>
                {if !block.paragraph.is_empty() {
                    view! { <p class="inner-paragraph">{block.paragraph.clone()}</p> }.into_any()
                } else {
                    ().into_any()
                }}
                <div class="inner-compare-table">
                    <table>
                        <thead>
                            <tr>
                                <th></th>
                                {columns.into_iter().map(|col| view! { <th>{col}</th> }).collect_view()}
                            </tr>
                        </thead>
                        <tbody>
                            {rows
                                .into_iter()
                                .map(|row| view! {
                                    <tr>
                                        <th scope="row">{row.label}</th>
                                        {row.values.into_iter().map(|value| view! { <td>{value}</td> }).collect_view()}
                                    </tr>
                                })
                                .collect_view()}
                        </tbody>
                    </table>
                </div>
                {button.as_ref().map(|btn| view! {
                    <div class="inner-compare-cta">
                        <LinkButton label=btn.label.clone() href=btn.href.clone() />
                    </div>
                })}
            </div>
        </section>
    }
}

#[component]
fn BasicBlock(block: Block) -> impl IntoView {
    let lines = block.lines.clone();
    let button = block.button.clone();
    let image = block.image.clone();

    view! {
        <section class="inner-basic">
            <div class="container">
                <div class="inner-basic-inner">
                    <div class="inner-basic-copy">
                        <h2 class="inner-basic-heading">{block.heading.clone()}</h2>
                        {if !block.paragraph.is_empty() {
                            view! { <p class="inner-paragraph">{block.paragraph.clone()}</p> }.into_any()
                        } else {
                            ().into_any()
                        }}
                        {lines.into_iter().map(|line| view! { <p class="inner-basic-line">{line}</p> }).collect_view()}
                        {button.as_ref().map(|btn| view! {
                            <LinkButton label=btn.label.clone() href=btn.href.clone() />
                        })}
                    </div>
                    {if !image.is_empty() {
                        view! { <img class="inner-basic-image" src=image alt="" loading="lazy" /> }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>
            </div>
        </section>
    }
}

#[component]
fn CardsBlock(block: Block) -> impl IntoView {
    let items = block.items.clone();
    let image = block.card_image.clone();
    let image_alt = block.card_image_alt.clone();
    let heading = block.heading.clone();

    view! {
        <section class="inner-cards">
            <div class="container">
                <h2 class="inner-section-title">{heading}</h2>
                {if !image.is_empty() {
                    view! { <img class="inner-cards-image" src=image alt=image_alt loading="lazy" /> }.into_any()
                } else {
                    ().into_any()
                }}
                <div class="inner-cards-grid">
                    {items
                        .into_iter()
                        .map(|item| view! {
                            <div class="inner-card">
                                {if !item.image.is_empty() {
                                    view! { <img class="inner-card-icon" src=item.image alt=item.image_alt loading="lazy" /> }.into_any()
                                } else {
                                    ().into_any()
                                }}
                                <h3 class="inner-card-title">{item.title}</h3>
                                <p class="inner-card-body">{item.body}</p>
                            </div>
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

#[component]
fn SplitBlock(block: Block) -> impl IntoView {
    let image = block.image.clone();
    let image_alt = block.image_alt.clone();
    let button = block.button.clone();
    let stats = block.stats.clone();

    view! {
        <section class="inner-split">
            <div class="container">
                <div class="inner-split-grid">
                    <div class="inner-split-copy">
                        {if !block.eyebrow.is_empty() {
                            view! { <div class="inner-eyebrow">{block.eyebrow.clone()}</div> }.into_any()
                        } else {
                            ().into_any()
                        }}
                        <h2 class="inner-section-title">{block.heading.clone()}</h2>
                        {block.paragraphs.into_iter().map(|p| view! { <p class="inner-paragraph">{p}</p> }).collect_view()}
                        {button.as_ref().map(|btn| view! {
                            <LinkButton label=btn.label.clone() href=btn.href.clone() />
                        })}
                        {if !stats.is_empty() {
                            view! {
                                <div class="inner-split-stats">
                                    {stats
                                        .into_iter()
                                        .map(|stat| view! {
                                            <div class="inner-stat">
                                                <div class="inner-stat-value">{stat.value}</div>
                                                <div class="inner-stat-label">{stat.body}</div>
                                            </div>
                                        })
                                        .collect_view()}
                                </div>
                            }.into_any()
                        } else {
                            ().into_any()
                        }}
                    </div>
                    {if !block.video.is_empty() {
                        view! {
                            <div class="inner-split-video">
                                <AutoVideo src=block.video.clone() poster=block.poster.clone() label=block.heading.clone() />
                            </div>
                        }.into_any()
                    } else if !image.is_empty() {
                        view! { <img class="inner-split-image" src=image alt=image_alt loading="lazy" /> }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>
            </div>
        </section>
    }
}

#[component]
fn ContactBlock(block: Block) -> impl IntoView {
    let (sent, set_sent) = signal(false);
    let submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        set_sent.set(true);
    };
    let image = block.image.clone();

    view! {
        <section class="inner-contact">
            {if !image.is_empty() {
                view! {
                    <div class="inner-contact-bg" aria-hidden="true">
                        <img src=image alt="" loading="lazy" />
                        <div class="inner-contact-veil"></div>
                    </div>
                }.into_any()
            } else {
                ().into_any()
            }}
            <div class="container inner-contact-inner">
                <div class="inner-contact-copy">
                    {if !block.heading.is_empty() {
                        view! { <h1 class="inner-contact-title">{block.heading.clone()}</h1> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    {block.paragraphs.into_iter().map(|p| view! { <p class="inner-contact-text">{p}</p> }).collect_view()}
                    {if !block.address.is_empty() {
                        view! { <p class="inner-contact-address">{block.address.clone()}</p> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    {if !block.socials.is_empty() {
                        view! {
                            <div class="inner-socials">
                                {block
                                    .socials
                                    .into_iter()
                                    .map(|social| {
                                        let (href, target, rel) = link_target(&social.href);
                                        view! {
                                            <a class="inner-social" href=href target=target rel=rel>{social.label}</a>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>
                <div class="inner-contact-card">
                    {move || {
                        if sent.get() {
                            view! {
                                <div class="inner-form-done">
                                    <p><strong>"Thank you."</strong>" Your message has been received."</p>
                                    <button type="button" class="btn-main" on:click=move |_| set_sent.set(false)>
                                        <span>"Send another message"</span>
                                    </button>
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <form class="inner-contact-form" on:submit=submit>
                                    <label>
                                        <span>"First name*"</span>
                                        <input type="text" name="first-name" autocomplete="given-name" required />
                                    </label>
                                    <label>
                                        <span>"Last name*"</span>
                                        <input type="text" name="last-name" autocomplete="family-name" required />
                                    </label>
                                    <label>
                                        <span>"Company name*"</span>
                                        <input type="text" name="company" autocomplete="organization" required />
                                    </label>
                                    <label>
                                        <span>"Job title*"</span>
                                        <input type="text" name="job-title" autocomplete="organization-title" />
                                    </label>
                                    <label class="inner-contact-field--full">
                                        <span>"Work email*"</span>
                                        <input type="email" name="email" autocomplete="email" required />
                                    </label>
                                    <label class="inner-contact-field--full">
                                        <span>"What can we help you with?*"</span>
                                        <select name="topic" required>
                                            <option value="">"Please select"</option>
                                            <option value="procurement">"Run an RFP / procurement"</option>
                                            <option value="advisory">"Advisory services"</option>
                                            <option value="due-diligence">"Due diligence"</option>
                                            <option value="intelligence">"Intelligence and data"</option>
                                            <option value="other">"Something else"</option>
                                        </select>
                                    </label>
                                    <label class="inner-contact-field--full">
                                        <span>"Message*"</span>
                                        <textarea name="message" rows="4" required></textarea>
                                    </label>
                                    <label class="inner-contact-check inner-contact-field--full">
                                        <input type="checkbox" name="updates" />
                                        <span>"Please keep me up-to-date on carbon markets and news from Abatable."</span>
                                    </label>
                                    <label class="inner-contact-check inner-contact-field--full">
                                        <input type="checkbox" name="terms" required />
                                        <span>"I accept Abatable's Terms and Conditions"</span>
                                    </label>
                                    <button type="submit" class="btn-main inner-contact-field--full"><span>"Send message"</span></button>
                                </form>
                            }.into_any()
                        }
                    }}
                </div>
            </div>
        </section>
    }
}

#[component]
fn LegalBlock(block: Block) -> impl IntoView {
    let items = block.items.clone();
    let toc = block.toc.clone();

    view! {
        <section class="inner-legal">
            <div class="container inner-legal-layout">
                {if !toc.is_empty() {
                    view! {
                        <aside class="inner-legal-toc">
                            <h2 class="inner-toc-heading">{block.toc_heading.clone()}</h2>
                            <ul>
                                {toc.into_iter().map(|item| view! { <li>{item}</li> }).collect_view()}
                            </ul>
                        </aside>
                    }.into_any()
                } else {
                    ().into_any()
                }}
                <div class="inner-legal-body">
                    {items
                        .into_iter()
                        .map(|item| match item.kind.as_str() {
                            "h2" => view! { <h2>{item.text}</h2> }.into_any(),
                            "h3" => view! { <h3>{item.text}</h3> }.into_any(),
                            _ => view! { <p>{item.text}</p> }.into_any(),
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

#[component]
fn MediaBlock(block: Block) -> impl IntoView {
    let video = block.video.clone();
    let image = block.image.clone();

    view! {
        <section class="inner-media">
            <div class="container">
                {if !video.is_empty() {
                    view! {
                        <div class="inner-media-video">
                            <ClickToPlayVideo
                                src=video
                                poster=image.clone()
                                label="Abatable platform demo".to_string()
                            />
                        </div>
                    }.into_any()
                } else if !image.is_empty() {
                    view! { <img class="inner-media-image" src=image alt="" loading="lazy" /> }.into_any()
                } else {
                    ().into_any()
                }}
            </div>
        </section>
    }
}

#[component]
fn PlatformStepsBlock(block: Block) -> impl IntoView {
    let items = block.items.clone();
    let count = items.len().max(1);
    let (index, set_index) = signal(0usize);
    let paused = RwSignal::new(false);
    every(6000, move || {
        if !paused.get_untracked() {
            set_index.update(|value| *value = (*value + 1) % count);
        }
    });

    view! {
        <section class="inner-steps">
            <div class="container">
                <div class="inner-steps-list">
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            let is_active = Memo::new(move |_| index.get() == i);
                            view! {
                                <div
                                    class=move || format!("inner-step {}", if is_active.get() { "is-active" } else { "" })
                                    on:click=move |_| {
                                        set_index.set(i);
                                        paused.set(true);
                                    }
                                >
                                    <div class="inner-step-copy">
                                        <h2 class="inner-step-title">{item.title.clone()}</h2>
                                        <p class="inner-step-text">{item.body}</p>
                                    </div>
                                    <div class="inner-step-visual">
                                        {if !item.video.is_empty() {
                                            view! {
                                                <AutoVideo
                                                    src=item.video
                                                    poster=item.poster
                                                    label=item.title
                                                    active=is_active
                                                />
                                            }.into_any()
                                        } else if !item.image.is_empty() {
                                            view! { <img src=item.image alt=item.image_alt loading="lazy" /> }.into_any()
                                        } else {
                                            ().into_any()
                                        }}
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

// ---------------------------------------------------------------------------
// Procurement process and results
// ---------------------------------------------------------------------------

#[component]
fn ProcessBlock(block: Block) -> impl IntoView {
    let items = block.items.clone();

    view! {
        <section class="inner-process">
            <div class="container inner-process-layout">
                <aside class="inner-process-menu">
                    {items
                        .iter()
                        .enumerate()
                        .map(|(i, item)| {
                            let href = format!("#process-{}", i + 1);
                            let label = if item.label.is_empty() {
                                item.title.clone()
                            } else {
                                item.label.clone()
                            };
                            view! { <a class="inner-process-link" href=href>{label}</a> }
                        })
                        .collect_view()}
                </aside>
                <div class="inner-process-list">
                    {items
                        .into_iter()
                        .enumerate()
                        .map(|(i, item)| {
                            let anchor = format!("process-{}", i + 1);
                            view! {
                                <article class="inner-process-item" id=anchor>
                                    <div class="inner-process-copy">
                                        <h3 class="inner-process-title">{item.title}</h3>
                                        {if !item.subtitle.is_empty() {
                                            view! { <div class="inner-process-subtitle">{item.subtitle}</div> }.into_any()
                                        } else {
                                            ().into_any()
                                        }}
                                        <p class="inner-process-body">{item.body}</p>
                                        {if !item.bullets.is_empty() {
                                            view! {
                                                <div class="inner-process-access">
                                                    {if i == 0 {
                                                        view! { <div class="inner-process-eyebrow">"Get access to:"</div> }.into_any()
                                                    } else {
                                                        ().into_any()
                                                    }}
                                                    <ul>
                                                        {item.bullets.into_iter().map(|b| view! { <li>{b}</li> }).collect_view()}
                                                    </ul>
                                                </div>
                                            }.into_any()
                                        } else {
                                            ().into_any()
                                        }}
                                    </div>
                                    {if !item.image.is_empty() {
                                        view! { <img class="inner-process-image" src=item.image alt=item.image_alt loading="lazy" /> }.into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                </article>
                            }
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

#[component]
fn ResultsBlock(block: Block) -> impl IntoView {
    view! {
        <section class="inner-results">
            <div class="container">
                <div class="inner-results-head">
                    {if !block.eyebrow.is_empty() {
                        view! { <div class="inner-eyebrow">{block.eyebrow.clone()}</div> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    <h2 class="inner-section-title">{block.heading.clone()}</h2>
                </div>
                <div class="inner-results-grid">
                    {block
                        .items
                        .into_iter()
                        .map(|item| view! {
                            <div class="inner-result">
                                <div class="inner-result-value">{item.value}</div>
                                <div class="inner-result-label">{item.label}</div>
                            </div>
                        })
                        .collect_view()}
                </div>
            </div>
        </section>
    }
}

// ---------------------------------------------------------------------------
// Page assembly
// ---------------------------------------------------------------------------

fn render_block(block: &Block, first: bool) -> AnyView {
    match block.kind.as_str() {
        "flip" => view! { <FlipBlock block=block.clone() /> }.into_any(),
        "compare" => view! { <CompareBlock block=block.clone() /> }.into_any(),
        "basic" => view! { <BasicBlock block=block.clone() /> }.into_any(),
        "cards" => view! { <CardsBlock block=block.clone() /> }.into_any(),
        "split" => view! { <SplitBlock block=block.clone() /> }.into_any(),
        "contact" => view! { <ContactBlock block=block.clone() /> }.into_any(),
        "legal" => view! { <LegalBlock block=block.clone() /> }.into_any(),
        "media" => view! { <MediaBlock block=block.clone() /> }.into_any(),
        "hero" | "banner" => {
            let hero_class = if block.theme == "dark" {
                "inner-hero inner-hero--dark"
            } else {
                "inner-hero"
            };
            let has_search = block.search;
            view! {
                <section class=hero_class>
                    <div class="container">
                        {if !block.eyebrow.is_empty() {
                            view! { <div class="inner-eyebrow">{block.eyebrow.clone()}</div> }.into_any()
                        } else {
                            ().into_any()
                        }}
                        <h1 class="inner-title">{block.heading.clone()}</h1>
                        {if !block.paragraph.is_empty() {
                            view! { <p class="inner-paragraph">{block.paragraph.clone()}</p> }.into_any()
                        } else {
                            ().into_any()
                        }}
                        {if has_search {
                            view! {
                                <div class="inner-hero-search">
                                    <SearchBox
                                        placeholder="I'm looking for...".to_string()
                                        on_submit={move |query: String| {
                                            navigate_to_search(&query, &crate::utils::Current());
                                        }}
                                    />
                                </div>
                            }.into_any()
                        } else {
                            ().into_any()
                        }}
                        {block.button.as_ref().map(|btn| view! {
                            <LinkButton label=btn.label.clone() href=btn.href.clone() />
                        })}
                    </div>
                </section>
            }.into_any()
        }
        "showcase" => {
            let section_class = if first {
                "inner-showcase inner-showcase--hero"
            } else {
                "inner-showcase"
            };
            let has_visual = !block.video.is_empty() || !block.image.is_empty();
            view! {
                <section class=section_class>
                    <div class="container">
                        <div class=if has_visual { "inner-showcase-grid" } else { "inner-showcase-grid inner-showcase-grid--split-copy" }>
                            <div class="inner-showcase-text">
                                {if !block.eyebrow.is_empty() {
                                    view! { <div class="inner-eyebrow">{block.eyebrow.clone()}</div> }.into_any()
                                } else {
                                    ().into_any()
                                }}
                                {if first {
                                    view! { <h1 class="inner-section-title">{block.heading.clone()}</h1> }.into_any()
                                } else {
                                    view! { <h2 class="inner-section-title">{block.heading.clone()}</h2> }.into_any()
                                }}
                                {if !block.subheading.is_empty() {
                                    view! { <h3 class="inner-subtitle">{block.subheading.clone()}</h3> }.into_any()
                                } else {
                                    ().into_any()
                                }}
                            </div>
                            {if !has_visual {
                                view! {
                                    <div class="inner-showcase-aside">
                                        {if !block.paragraph.is_empty() {
                                            view! { <p class="inner-paragraph">{block.paragraph.clone()}</p> }.into_any()
                                        } else {
                                            ().into_any()
                                        }}
                                        {block.button.as_ref().map(|btn| view! {
                                            <LinkButton label=btn.label.clone() href=btn.href.clone() />
                                        })}
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <div class="inner-showcase-visual">
                                        {if !block.paragraph.is_empty() {
                                            view! { <p class="inner-paragraph inner-showcase-copy">{block.paragraph.clone()}</p> }.into_any()
                                        } else {
                                            ().into_any()
                                        }}
                                        {block.button.as_ref().map(|btn| view! {
                                            <LinkButton label=btn.label.clone() href=btn.href.clone() class="inner-showcase-btn" />
                                        })}
                                        {if !block.video.is_empty() {
                                            let poster = if block.poster.is_empty() {
                                                block.image.clone()
                                            } else {
                                                block.poster.clone()
                                            };
                                            view! {
                                                <div class="inner-showcase-video">
                                                    <ClickToPlayVideo
                                                        src=block.video.clone()
                                                        poster=poster
                                                        label=block.heading.clone()
                                                    />
                                                </div>
                                            }.into_any()
                                        } else {
                                            view! { <img src=block.image.clone() alt=block.image_alt.clone() loading="eager" /> }.into_any()
                                        }}
                                    </div>
                                }.into_any()
                            }}
                        </div>
                    </div>
                </section>
            }.into_any()
        }
        "logos" => view! { <LogosStrip block=block.clone() /> }.into_any(),
        "masked" => view! {
            <section class="inner-masked">
                <div class="container">
                    <div class="inner-masked-title">{block.heading.clone()}</div>
                </div>
            </section>
        }.into_any(),
        "tabs" => view! { <TabsBlock block=block.clone() /> }.into_any(),
        "stack" => view! { <StackBlock block=block.clone() /> }.into_any(),
        "stats" => view! { <StatsBlock block=block.clone() /> }.into_any(),
        "story" => view! { <StoryBlock block=block.clone() /> }.into_any(),
        "team" => view! { <TeamBlock block=block.clone() /> }.into_any(),
        "process" => view! { <ProcessBlock block=block.clone() /> }.into_any(),
        "results" => view! { <ResultsBlock block=block.clone() /> }.into_any(),
        "reviews" => view! { <ReviewsBlock block=block.clone() /> }.into_any(),
        "resources" | "listing" | "featured" => view! { <ResourceCards block=block.clone() /> }.into_any(),
        "faqs" => view! { <FaqBlock block=block.clone() /> }.into_any(),
        "cta" => view! { <CtaBlock block=block.clone() /> }.into_any(),
        "platform_steps" => view! { <PlatformStepsBlock block=block.clone() /> }.into_any(),
        _ => view! {
            <section class="inner-block">
                <div class="container">
                    <h2>{block.heading.clone()}</h2>
                    {if !block.paragraph.is_empty() {
                        view! { <p>{block.paragraph.clone()}</p> }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>
            </section>
        }.into_any(),
    }
}

/// Renders the sections of one page from `src/data/pages.json`.
/// Each route has its own page component in `src/pages/` that passes its
/// route here (for example `PlatformPage` passes `"/platform"`).
#[component]
pub fn InnerPage(slug: &'static str) -> impl IntoView {
    let blocks = crate::data::page(slug)
        .map(|p| p.blocks.clone())
        .unwrap_or_default();
    view! {
        <div class="inner-page">
            {blocks
                .iter()
                .enumerate()
                .map(|(i, block)| render_block(block, i == 0))
                .collect::<Vec<_>>()}
        </div>
    }
}
