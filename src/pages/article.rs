use leptos::prelude::*;

use crate::components::icons::ArrowLeft;
use crate::data::{article, articles, ArticleBlock, ArticleData};

fn section_meta(section: &str) -> (&'static str, &'static str) {
    match section {
        "blog" => ("Back to blog", "/resources/blog"),
        "reports" => ("Back to reports", "/resources/reports"),
        "case-studies" => ("Back to case studies", "/resources/case-studies"),
        "webinars-events" => ("Back to webinars & events", "/resources/webinars-events"),
        _ => ("Back to resources", "/resources"),
    }
}

fn slugify_heading(text: &str) -> String {
    text.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn render_article_block(block: &ArticleBlock) -> AnyView {
    match block.kind.as_str() {
        "h2" => {
            let id = slugify_heading(&block.text);
            view! { <h2 id=id class="article-h2">{block.text.clone()}</h2> }.into_any()
        }
        "h3" => view! { <h3 class="article-h3">{block.text.clone()}</h3> }.into_any(),
        "h4" => view! { <h4 class="article-h4">{block.text.clone()}</h4> }.into_any(),
        "p" => view! { <p class="article-p">{block.text.clone()}</p> }.into_any(),
        "quote" => {
            view! { <blockquote class="article-quote">{block.text.clone()}</blockquote> }.into_any()
        }
        "ul" => view! {
            <ul class="article-list">
                {block
                    .items
                    .iter()
                    .map(|item| view! { <li>{item.clone()}</li> })
                    .collect_view()}
            </ul>
        }
        .into_any(),
        "ol" => view! {
            <ol class="article-list article-list--ordered">
                {block
                    .items
                    .iter()
                    .map(|item| view! { <li>{item.clone()}</li> })
                    .collect_view()}
            </ol>
        }
        .into_any(),
        "image" => {
            if block.src.is_empty() {
                ().into_any()
            } else {
                view! {
                    <figure class="article-figure">
                        <img src=block.src.clone() alt=block.alt.clone() loading="lazy" />
                        {if !block.text.is_empty() {
                            view! { <figcaption>{block.text.clone()}</figcaption> }.into_any()
                        } else {
                            ().into_any()
                        }}
                    </figure>
                }
                .into_any()
            }
        }
        "embed" => {
            if block.src.is_empty() {
                ().into_any()
            } else {
                view! {
                    <div class="article-embed">
                        <iframe
                            src=block.src.clone()
                            title=block.alt.clone()
                            allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture"
                            allowfullscreen=true
                        ></iframe>
                    </div>
                }
                .into_any()
            }
        }
        _ => ().into_any(),
    }
}

fn related_articles(current: &ArticleData) -> Vec<&'static ArticleData> {
    let mut list: Vec<&'static ArticleData> = articles()
        .values()
        .filter(|a| a.section == current.section && a.path != current.path && !a.title.is_empty())
        .collect();
    // Prefer cards that have local cover images first, then alphabetical for stability.
    list.sort_by(|a, b| {
        let a_img = !a.image.is_empty();
        let b_img = !b.image.is_empty();
        b_img.cmp(&a_img).then_with(|| a.title.cmp(&b.title))
    });
    list.truncate(3);
    list
}

#[component]
fn ReportAccessCard(title: String, pdf_url: String) -> impl IntoView {
    let sent = RwSignal::new(false);
    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        sent.set(true);
    };

    view! {
        <section class="article-report-gate">
            <div class="container">
                <div class="article-report-card">
                    <div class="article-report-copy">
                        <div class="inner-eyebrow">"Report access"</div>
                        <h2>"Access the full report"</h2>
                        <p>{format!("Enter your work details below to request “{}”.", title)}</p>
                        {if !pdf_url.is_empty() {
                            view! {
                                <a class="btn-main article-report-dl" href=pdf_url target="_blank" rel="noopener noreferrer">
                                    <span>"Open PDF"</span>
                                </a>
                            }.into_any()
                        } else {
                            ().into_any()
                        }}
                    </div>
                    <div class="article-report-form-wrap">
                        {move || {
                            if sent.get() {
                                view! {
                                    <div class="inner-form-done">
                                        <p><strong>"Request received."</strong>" Our team has prepared your copy in this preview."</p>
                                        <button type="button" class="btn-main" on:click=move |_| sent.set(false)>
                                            <span>"Submit another request"</span>
                                        </button>
                                    </div>
                                }.into_any()
                            } else {
                                view! {
                                    <form class="inner-cta-form" on:submit=on_submit>
                                        <label>
                                            <span>"Full name"</span>
                                            <input type="text" name="name" autocomplete="name" required />
                                        </label>
                                        <label>
                                            <span>"Work email"</span>
                                            <input type="email" name="email" autocomplete="email" required />
                                        </label>
                                        <label>
                                            <span>"Company"</span>
                                            <input type="text" name="company" autocomplete="organization" required />
                                        </label>
                                        <button type="submit" class="btn-main">
                                            <span>"Access report"</span>
                                        </button>
                                    </form>
                                }.into_any()
                            }
                        }}
                    </div>
                </div>
            </div>
        </section>
    }
}

/// Renders any `/blog/*`, `/reports/*`, `/case-studies/*`, or `/webinars-events/*` page.
#[component]
pub fn ArticlePage(path: String) -> impl IntoView {
    let maybe_article = article(&path);

    let Some(data) = maybe_article else {
        let fallback_section = path.trim_start_matches('/').split('/').next().unwrap_or("resources");
        let (back_label, back_href) = section_meta(fallback_section);
        return view! {
            <div class="inner-page article-page">
                <section class="article-hero">
                    <div class="container">
                        <a class="article-back" href=back_href>
                            <ArrowLeft />
                            <span>{back_label}</span>
                        </a>
                        <h1 class="article-title">"Resource not found"</h1>
                        <p class="article-subtitle">"This item is not available in the local archive."</p>
                        <a class="btn-main" href="/resources"><span>"Browse all resources"</span></a>
                    </div>
                </section>
            </div>
        }.into_any();
    };

    let (back_label, back_href) = section_meta(&data.section);
    let related = related_articles(data);
    let has_sidebar = !data.authors.is_empty() || !data.toc.is_empty();

    view! {
        <div class="inner-page article-page">
            <section class="article-hero">
                <div class="container">
                    <a class="article-back" href=back_href>
                        <ArrowLeft />
                        <span>{back_label}</span>
                    </a>
                    <div class="article-hero-meta">
                        <span class="inner-resource-tag">{data.category.clone()}</span>
                        {if !data.date.is_empty() {
                            view! { <span class="article-date">{data.date.clone()}</span> }.into_any()
                        } else {
                            ().into_any()
                        }}
                    </div>
                    <h1 class="article-title">{data.title.clone()}</h1>
                    {if !data.subtitle.is_empty() {
                        view! { <p class="article-subtitle">{data.subtitle.clone()}</p> }.into_any()
                    } else {
                        ().into_any()
                    }}
                    {if !data.image.is_empty() {
                        view! {
                            <div class="article-hero-media">
                                <img
                                    src=data.image.clone()
                                    alt=data.image_alt.clone()
                                    loading="eager"
                                    fetchpriority="high"
                                />
                            </div>
                        }.into_any()
                    } else {
                        ().into_any()
                    }}
                </div>
            </section>

            {if data.has_report_form {
                view! { <ReportAccessCard title=data.title.clone() pdf_url=data.pdf_url.clone() /> }.into_any()
            } else {
                ().into_any()
            }}

            <section class="article-body-section">
                <div class="container">
                    <div class=if has_sidebar { "article-layout article-layout--with-side" } else { "article-layout" }>
                        {if has_sidebar {
                            view! {
                                <aside class="article-side">
                                    {if !data.authors.is_empty() {
                                        view! {
                                            <div class="article-side-block">
                                                <div class="article-side-title">"Authors"</div>
                                                <div class="article-authors">
                                                    {data
                                                        .authors
                                                        .iter()
                                                        .map(|author| {
                                                            view! {
                                                                <div class="article-author">
                                                                    {if !author.avatar.is_empty() {
                                                                        view! {
                                                                            <img src=author.avatar.clone() alt=author.name.clone() loading="lazy" />
                                                                        }.into_any()
                                                                    } else {
                                                                        ().into_any()
                                                                    }}
                                                                    <span>{author.name.clone()}</span>
                                                                </div>
                                                            }
                                                        })
                                                        .collect_view()}
                                                </div>
                                            </div>
                                        }.into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                    {if !data.toc.is_empty() {
                                        view! {
                                            <div class="article-side-block">
                                                <div class="article-side-title">"Contents"</div>
                                                <nav class="article-toc" aria-label="Table of contents">
                                                    {data
                                                        .toc
                                                        .iter()
                                                        .map(|heading| {
                                                            let href = format!("#{}", slugify_heading(heading));
                                                            view! { <a href=href>{heading.clone()}</a> }
                                                        })
                                                        .collect_view()}
                                                </nav>
                                            </div>
                                        }.into_any()
                                    } else {
                                        ().into_any()
                                    }}
                                </aside>
                            }.into_any()
                        } else {
                            ().into_any()
                        }}
                        <article class="article-content">
                            {data.blocks.iter().map(render_article_block).collect_view()}
                        </article>
                    </div>
                </div>
            </section>

            {if !related.is_empty() {
                view! {
                    <section class="article-related">
                        <div class="container">
                            <div class="article-related-head">
                                <h2>"Related resources"</h2>
                                <a class="btn-main btn-secondary" href=back_href>
                                    <span>"View all"</span>
                                </a>
                            </div>
                            <div class="inner-resources-grid">
                                {related
                                    .into_iter()
                                    .map(|item| {
                                        view! {
                                            <a class="inner-resource-card" href=item.path.clone()>
                                                {if !item.image.is_empty() {
                                                    view! {
                                                        <div class="inner-resource-media">
                                                            <img src=item.image.clone() alt=item.image_alt.clone() loading="lazy" />
                                                        </div>
                                                    }.into_any()
                                                } else {
                                                    ().into_any()
                                                }}
                                                <div class="inner-resource-body">
                                                    <div class="inner-resource-tag">{item.category.clone()}</div>
                                                    <h3>{item.title.clone()}</h3>
                                                    {if !item.date.is_empty() {
                                                        view! { <div class="inner-resource-date">{item.date.clone()}</div> }.into_any()
                                                    } else {
                                                        ().into_any()
                                                    }}
                                                </div>
                                            </a>
                                        }
                                    })
                                    .collect_view()}
                            </div>
                        </div>
                    </section>
                }.into_any()
            } else {
                ().into_any()
            }}
        </div>
    }
    .into_any()
}
