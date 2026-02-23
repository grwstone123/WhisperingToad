use scraper::{Html, Selector};
use url::Url;

#[derive(Debug, Clone)]
pub struct ExtractedPage {
    pub title: Option<String>,
    pub meta_description: Option<String>,
    pub h1: Option<String>,
    pub h1_count: usize,
    pub canonical: Option<String>,
    pub word_count: usize,
    pub outlinks: Vec<String>
}

fn selector(raw: &str) -> Selector {
    Selector::parse(raw).expect("valid selector")
}

fn clean_text(value: &str) -> Option<String> {
    let compact = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.is_empty() {
        None
    } else {
        Some(compact)
    }
}

pub fn extract_from_html(base_url: &str, html: &str) -> ExtractedPage {
    let document = Html::parse_document(html);
    let title_selector = selector("title");
    let meta_selector = selector("meta[name='description']");
    let h1_selector = selector("h1");
    let canonical_selector = selector("link[rel='canonical']");
    let link_selector = selector("a[href]");

    let title = document
        .select(&title_selector)
        .next()
        .and_then(|el| clean_text(&el.text().collect::<Vec<_>>().join(" ")));

    let meta_description = document
        .select(&meta_selector)
        .next()
        .and_then(|el| el.value().attr("content"))
        .and_then(clean_text);

    let h1_nodes: Vec<String> = document
        .select(&h1_selector)
        .filter_map(|el| clean_text(&el.text().collect::<Vec<_>>().join(" ")))
        .collect();

    let h1 = h1_nodes.first().cloned();
    let h1_count = h1_nodes.len();

    let canonical = document
        .select(&canonical_selector)
        .next()
        .and_then(|el| el.value().attr("href"))
        .and_then(clean_text);

    let base = Url::parse(base_url).ok();
    let mut outlinks = Vec::new();
    for link in document.select(&link_selector) {
        let Some(href) = link.value().attr("href") else {
            continue;
        };

        if href.starts_with('#') || href.starts_with("javascript:") || href.starts_with("mailto:") {
            continue;
        }

        let resolved = if let Some(base_url) = &base {
            base_url.join(href).ok()
        } else {
            Url::parse(href).ok()
        };

        if let Some(url) = resolved {
            outlinks.push(url.to_string());
        }
    }

    outlinks.sort();
    outlinks.dedup();

    let word_count = document
        .root_element()
        .text()
        .flat_map(|segment| segment.split_whitespace())
        .count();

    ExtractedPage {
        title,
        meta_description,
        h1,
        h1_count,
        canonical,
        word_count,
        outlinks
    }
}
