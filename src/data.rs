use serde::Deserialize;
use std::collections::HashMap;
use std::sync::OnceLock;

// ---------------------------------------------------------------------------
// Site-wide data (navigation and footer)
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct SiteData {
    #[serde(default)]
    pub title: String,
    pub nav: Nav,
    pub footer: Footer,
}

#[derive(Deserialize)]
pub struct Nav {
    pub logo_dark: String,
    pub logo_light: String,
    pub home_href: String,
    pub links: Vec<NavLink>,
    pub actions: NavActions,
    pub solutions: MenuPanel,
    pub resources: ResourcesPanel,
}

#[derive(Deserialize)]
pub struct NavLink {
    pub label: String,
    pub href: Option<String>,
    pub panel: Option<String>,
}

#[derive(Deserialize)]
pub struct NavActions {
    pub sign_in: ActionLink,
    pub talk_to_us: ActionLink,
}

#[derive(Deserialize)]
pub struct ActionLink {
    pub label: String,
    pub href: String,
}

#[derive(Deserialize)]
pub struct MenuPanel {
    pub columns: Vec<MenuColumn>,
}

#[derive(Deserialize)]
pub struct MenuColumn {
    pub title: String,
    pub items: Vec<MenuItem>,
}

#[derive(Deserialize)]
pub struct MenuItem {
    pub title: String,
    pub description: String,
    pub href: String,
    pub icon: String,
}

#[derive(Deserialize)]
pub struct ResourcesPanel {
    pub columns: Vec<MenuColumn>,
    pub featured: FeaturedResource,
}

#[derive(Deserialize)]
pub struct FeaturedResource {
    pub eyebrow: String,
    pub title: String,
    pub meta: String,
    pub image: String,
    pub image_alt: String,
    pub href: String,
}

#[derive(Deserialize)]
pub struct Footer {
    pub statement: String,
    pub contact: ActionLink,
    pub groups: Vec<FooterGroup>,
    pub copyright: String,
    pub legal_links: Vec<FooterLink>,
    pub badges: Vec<FooterBadge>,
}

#[derive(Deserialize)]
pub struct FooterGroup {
    pub title: String,
    pub links: Vec<FooterLink>,
}

#[derive(Deserialize)]
pub struct FooterLink {
    pub label: String,
    pub href: String,
}

#[derive(Deserialize)]
pub struct FooterBadge {
    pub image: String,
    pub alt: String,
    pub class: String,
}

// ---------------------------------------------------------------------------
// Home page data
// ---------------------------------------------------------------------------

#[derive(Deserialize)]
pub struct HomeData {
    pub hero: Hero,
    pub trusted: Trusted,
    pub masked_heading: String,
    pub steps: Steps,
    pub platform: Platform,
    pub tilt: Tilt,
    pub results: Results,
    pub reviews: Vec<Review>,
    pub resources: Resources,
    pub cta: Cta,
}

#[derive(Deserialize)]
pub struct Hero {
    pub heading_lines: Vec<String>,
    pub side_lines: Vec<String>,
    pub dots: Vec<HeroDot>,
}

#[derive(Deserialize)]
pub struct HeroDot {
    pub label: String,
    pub target: String,
}

#[derive(Deserialize)]
pub struct Trusted {
    pub heading: String,
    pub partners: Vec<Partner>,
}

#[derive(Deserialize)]
pub struct Partner {
    pub name: String,
    pub logo: String,
    pub alt_logo: String,
    pub alt_name: String,
}

#[derive(Deserialize)]
pub struct Steps {
    pub items: Vec<Step>,
}

#[derive(Deserialize)]
pub struct Step {
    pub lines: Vec<String>,
    pub text: String,
    pub video: String,
    pub label: String,
}

#[derive(Deserialize)]
pub struct Platform {
    pub heading: String,
    pub paragraph: String,
    pub button: ActionLink,
    pub poster: String,
    pub poster_alt: String,
    pub video: String,
}

#[derive(Deserialize)]
pub struct Tilt {
    pub heading: String,
    pub subtitle: String,
    pub cards: Vec<TiltCard>,
}

#[derive(Deserialize)]
pub struct TiltCard {
    pub title: String,
    pub body: String,
    pub icon: String,
    pub theme: String,
}

#[derive(Deserialize)]
pub struct Results {
    pub intro: String,
    pub stats: Vec<Stat>,
}

#[derive(Deserialize)]
pub struct Stat {
    pub value: String,
    pub label: String,
}

#[derive(Deserialize)]
pub struct Review {
    pub label: String,
    pub quote: String,
    pub client: String,
    pub avatar: String,
    pub logo: String,
    pub logo_alt: String,
    pub link: Option<String>,
}

#[derive(Deserialize)]
pub struct Resources {
    pub heading: String,
    pub button: ActionLink,
    pub cards: Vec<ResourceCard>,
}

#[derive(Deserialize)]
pub struct ResourceCard {
    pub title: String,
    pub category: String,
    pub date: String,
    pub image: String,
    pub image_alt: String,
    pub href: String,
}

#[derive(Deserialize)]
pub struct Cta {
    pub heading_lines: Vec<String>,
    pub button: ActionLink,
    pub background: String,
}

// ---------------------------------------------------------------------------
// Compile-time content loading. Edit the JSON files, then rebuild.
// ---------------------------------------------------------------------------

pub fn site() -> &'static SiteData {
    static SITE: OnceLock<SiteData> = OnceLock::new();
    SITE.get_or_init(|| {
        serde_json::from_str(include_str!("data/site.json")).expect("src/data/site.json is valid")
    })
}

pub fn home() -> &'static HomeData {
    static HOME: OnceLock<HomeData> = OnceLock::new();
    HOME.get_or_init(|| {
        serde_json::from_str(include_str!("data/home.json")).expect("src/data/home.json is valid")
    })
}

// ---------------------------------------------------------------------------
// Inner pages (everything except the homepage). Edit src/data/pages.json.
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Default, PartialEq)]
pub struct LinkData {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub href: String,
}

#[derive(Deserialize, Clone, Default)]
pub struct Outro {
    #[serde(default)]
    pub heading: String,
    #[serde(default)]
    pub button: Option<LinkData>,
}

#[derive(Deserialize, Clone, Default)]
pub struct Row {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub values: Vec<String>,
}

/// A flexible content item used by tabs, cards, logos, team members, reviews,
/// FAQs, legal blocks and resource cards.
#[derive(Deserialize, Clone, Default, PartialEq)]
pub struct Item {
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub eyebrow: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub heading: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub bullets: Vec<String>,
    #[serde(default)]
    pub image: String,
    #[serde(default)]
    pub image_alt: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub alt: String,
    #[serde(default)]
    pub href: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub quote: String,
    #[serde(default)]
    pub logo: String,
    #[serde(default)]
    pub logo_alt: String,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub link_label: String,
    #[serde(default)]
    pub bio: String,
    #[serde(default)]
    pub video: String,
    #[serde(default)]
    pub poster: String,
    #[serde(default)]
    pub paragraphs: Vec<String>,
    #[serde(default)]
    pub note_title: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub q: String,
    #[serde(default)]
    pub a: String,
    #[serde(default)]
    pub button: Option<LinkData>,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub values: Vec<String>,
}

#[derive(Deserialize, Clone, Default)]
pub struct Block {
    // The extraction writes content into any non-type field, so the JSON stores
    // content under keys like `heading` for every block type.

    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub theme: String,
    #[serde(default)]
    pub eyebrow: String,
    #[serde(default)]
    pub heading: String,
    #[serde(default)]
    pub subheading: String,
    #[serde(default)]
    pub caption: String,
    #[serde(default)]
    pub heading_level: String,
    #[serde(default)]
    pub paragraph: String,
    #[serde(default)]
    pub paragraphs: Vec<String>,
    #[serde(default)]
    pub lines: Vec<String>,
    #[serde(default)]
    pub button: Option<LinkData>,
    #[serde(default)]
    pub items: Vec<Item>,
    #[serde(default)]
    pub tabs: Vec<Item>,
    #[serde(default)]
    pub cards: Vec<Item>,
    #[serde(default)]
    pub logos: Vec<Item>,
    #[serde(default)]
    pub images: Vec<Item>,
    #[serde(default)]
    pub services_title: String,
    #[serde(default)]
    pub services: Vec<String>,
    #[serde(default)]
    pub outro: Option<Outro>,
    #[serde(default)]
    pub image: String,
    #[serde(default)]
    pub image_alt: String,
    #[serde(default)]
    pub video: String,
    #[serde(default)]
    pub poster: String,
    #[serde(default)]
    pub form: bool,
    #[serde(default)]
    pub button_only: bool,
    #[serde(default)]
    pub search: bool,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub address: String,
    #[serde(default)]
    pub socials: Vec<LinkData>,
    #[serde(default)]
    pub toc: Vec<String>,
    #[serde(default)]
    pub stats: Vec<Item>,
    #[serde(default)]
    pub columns: Vec<String>,
    #[serde(default)]
    pub rows: Vec<Row>,
    #[serde(default)]
    pub contact_form: bool,
    #[serde(default)]
    pub tab_heading: String,
    #[serde(default)]
    pub card_image: String,
    #[serde(default)]
    pub card_image_alt: String,
    #[serde(default)]
    pub toc_heading: String,
}

#[derive(Deserialize, Clone)]
pub struct PageData {
    pub slug: String,
    pub title: String,
    pub blocks: Vec<Block>,
}

pub fn pages() -> &'static HashMap<String, PageData> {
    static PAGES: OnceLock<HashMap<String, PageData>> = OnceLock::new();
    PAGES.get_or_init(|| {
        serde_json::from_str(include_str!("data/pages.json")).expect("src/data/pages.json is valid")
    })
}

pub fn doc_title() -> &'static str {
    static TITLE: OnceLock<String> = OnceLock::new();
    TITLE.get_or_init(|| {
        let mut title = "Abatable".to_string();
        let current = crate::utils::current_path();
        if !current.starts_with("/search") {
            if let Some(page) = page(&current) {
                title = page.title.clone();
            } else {
                title = site().title.clone();
            }
        }
        title
    })
}

pub fn page(slug: &str) -> Option<&'static PageData> {
    pages().get(slug.trim_matches('/'))
}

// ---------------------------------------------------------------------------
// Detail pages (blog posts, reports, case studies, webinars & events)
// ---------------------------------------------------------------------------

#[derive(Deserialize, Clone, Default)]
pub struct ArticleAuthor {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub avatar: String,
}

#[derive(Deserialize, Clone, Default)]
pub struct ArticleBlock {
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub src: String,
    #[serde(default)]
    pub alt: String,
    #[serde(default)]
    pub items: Vec<String>,
}

#[derive(Deserialize, Clone, Default)]
pub struct ArticleData {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub section: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub date: String,
    #[serde(default)]
    pub image: String,
    #[serde(default)]
    pub image_alt: String,
    #[serde(default)]
    pub authors: Vec<ArticleAuthor>,
    #[serde(default)]
    pub toc: Vec<String>,
    #[serde(default)]
    pub blocks: Vec<ArticleBlock>,
    #[serde(default)]
    pub pdf_url: String,
    #[serde(default)]
    pub has_report_form: bool,
}

pub fn articles() -> &'static HashMap<String, ArticleData> {
    static ARTICLES: OnceLock<HashMap<String, ArticleData>> = OnceLock::new();
    ARTICLES.get_or_init(|| {
        serde_json::from_str(include_str!("data/articles.json"))
            .expect("src/data/articles.json is valid")
    })
}

pub fn article(path: &str) -> Option<&'static ArticleData> {
    let trimmed = path.split(['?', '#']).next().unwrap_or(path).trim_end_matches('/');
    let key = if trimmed.starts_with('/') {
        trimmed.to_string()
    } else {
        format!("/{trimmed}")
    };
    articles().get(&key)
}

