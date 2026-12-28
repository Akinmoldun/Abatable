use std::collections::HashSet;

use leptos::prelude::*;

use crate::data::{articles, pages};
use crate::pages::inner::SearchBox;
use crate::utils::{is_external, local_href, navigate_to_search, query_param, Current};

#[derive(Clone, PartialEq)]
struct SearchHit {
    title: String,
    snippet: String,
    category: String,
    href: String,
}

fn collect_hits(raw_query: &str) -> Vec<SearchHit> {
    let q = raw_query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }

    let mut hits = Vec::new();
    let mut seen = HashSet::new();

    for page in pages().values() {
        if page.slug.trim_matches('/') == "search" {
            continue;
        }
        let page_href = local_href(&format!("/{}", page.slug.trim_matches('/')));

        for block in &page.blocks {
            // Resource/featured/listing cards
            for card in &block.cards {
                if card.title.is_empty() {
                    continue;
                }
                let hay = format!("{} {} {}", card.title, card.category, card.date).to_lowercase();
                if hay.contains(&q) {
                    let key = (card.href.clone(), card.title.clone());
                    if seen.insert(key) {
                        hits.push(SearchHit {
                            title: card.title.clone(),
                            snippet: card.date.clone(),
                            category: if card.category.is_empty() {
                                "Resource".to_string()
                            } else {
                                card.category.clone()
                            },
                            href: local_href(&card.href),
                        });
                    }
                }
            }

            // Page headings & paragraphs
            let hay = format!(
                "{} {} {} {}",
                page.title,
                block.heading,
                block.paragraph,
                block.paragraphs.join(" ")
            )
            .to_lowercase();
            if hay.contains(&q) && !block.heading.is_empty() {
                let key = (page_href.clone(), page.title.clone());
                if seen.insert(key) {
                    let snippet = if !block.paragraph.is_empty() {
                        block.paragraph.clone()
                    } else if let Some(first) = block.paragraphs.first() {
                        first.clone()
                    } else {
                        block.heading.clone()
                    };
                    hits.push(SearchHit {
                        title: page.title.clone(),
                        snippet,
                        category: "Page".to_string(),
                        href: page_href.clone(),
                    });
                }
            }

            // FAQ entries
            for item in &block.items {
                if !item.q.is_empty() {
                    let hay = format!("{} {}", item.q, item.a).to_lowercase();
                    if hay.contains(&q) {
                        let key = (page_href.clone(), item.q.clone());
                        if seen.insert(key) {
                            hits.push(SearchHit {
                                title: item.q.clone(),
                                snippet: item.a.clone(),
                                category: "FAQ".to_string(),
                                href: page_href.clone(),
                            });
                        }
                    }
                }
            }
        }
    }

    // Also search all blog posts, reports, case studies and webinars/events
    for art in articles().values() {
        if art.title.is_empty() {
            continue;
        }
        let body_match = art.blocks.iter().find(|b| {
            b.text.to_lowercase().contains(&q)
                || b.items.iter().any(|it| it.to_lowercase().contains(&q))
        });
        let title_or_sub = art.title.to_lowercase().contains(&q)
            || art.subtitle.to_lowercase().contains(&q)
            || art.category.to_lowercase().contains(&q);
        if title_or_sub || body_match.is_some() {
            let key = (art.path.clone(), art.title.clone());
            if seen.insert(key) {
                let snippet = if !art.subtitle.is_empty() {
                    art.subtitle.clone()
                } else if let Some(b) = body_match {
                    b.text.chars().take(180).collect()
                } else {
                    art.date.clone()
                };
                hits.push(SearchHit {
                    title: art.title.clone(),
                    snippet,
                    category: if art.category.is_empty() {
                        "Article".to_string()
                    } else {
                        art.category.clone()
                    },
                    href: art.path.clone(),
                });
            }
        }
    }

    hits
}

/// Page for `/search`.
///
/// Client-side search across all pages, resources, articles and FAQs.
#[component]
pub fn SearchPage() -> impl IntoView {
    let current = Current();
    let query = Memo::new(move |_| {
        let _ = current.get();
        query_param("query")
    });
    let results = Memo::new(move |_| collect_hits(&query.get()));

    view! {
        <div class="inner-page">
            <section class="inner-hero inner-hero--dark">
                <div class="container">
                    <div class="inner-eyebrow">"Search"</div>
                    <h1 class="inner-title">"Search results"</h1>
                    <p class="inner-paragraph">"Explore pages, reports, articles, case studies and FAQs across Abatable."</p>
                    <div class="inner-hero-search">
                        <SearchBox
                            placeholder="I'm looking for...".to_string()
                            initial_value=query.get_untracked()
                            on_submit={move |term: String| {
                                navigate_to_search(&term, &Current());
                            }}
                        />
                    </div>
                </div>
            </section>

            <section class="search-results-section">
                <div class="container">
                    {move || {
                        let q = query.get();
                        let hits = results.get();
                        if q.trim().is_empty() {
                            view! {
                                <div class="search-results-empty">
                                    <p>"Enter a keyword above to search Abatable."</p>
                                </div>
                            }.into_any()
                        } else if hits.is_empty() {
                            view! {
                                <div class="search-results-empty">
                                    <p>{format!("No results found for “{}”.", q.trim())}</p>
                                </div>
                            }.into_any()
                        } else {
                            let count = hits.len();
                            view! {
                                <p class="search-results-count">
                                    {format!(
                                        "Showing {} result{} for “{}”",
                                        count,
                                        if count == 1 { "" } else { "s" },
                                        q.trim()
                                    )}
                                </p>
                                <div class="search-results-list">
                                    {hits
                                        .into_iter()
                                        .map(|hit| {
                                            let external = is_external(&hit.href);
                                            view! {
                                                <a
                                                    class="search-result-item"
                                                    href=hit.href
                                                    target=if external { Some("_blank") } else { None }
                                                    rel=if external { Some("noopener noreferrer") } else { None }
                                                >
                                                    <span class="inner-resource-tag">{hit.category}</span>
                                                    <h2 class="search-result-title">{hit.title}</h2>
                                                    {if !hit.snippet.is_empty() {
                                                        view! { <p class="search-result-snippet">{hit.snippet}</p> }.into_any()
                                                    } else {
                                                        ().into_any()
                                                    }}
                                                </a>
                                            }
                                        })
                                        .collect_view()}
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
            </section>
        </div>
    }
}
