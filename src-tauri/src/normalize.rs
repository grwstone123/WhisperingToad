use std::collections::HashSet;

use url::Url;

use crate::error::AppResult;

pub fn normalize_url(raw: &str, include_params: &[String], exclude_params: &[String]) -> AppResult<String> {
    let mut parsed = Url::parse(raw)?;
    parsed.set_fragment(None);

    if parsed.path().is_empty() {
        parsed.set_path("/");
    }

    if (parsed.scheme() == "http" && parsed.port() == Some(80))
        || (parsed.scheme() == "https" && parsed.port() == Some(443))
    {
        let _ = parsed.set_port(None);
    }

    let include_set: HashSet<&str> = include_params.iter().map(String::as_str).collect();
    let exclude_set: HashSet<&str> = exclude_params.iter().map(String::as_str).collect();

    let mut pairs: Vec<(String, String)> = parsed
        .query_pairs()
        .map(|(k, v)| (k.into_owned(), v.into_owned()))
        .collect();

    if !include_set.is_empty() {
        pairs.retain(|(k, _)| include_set.contains(k.as_str()));
    } else if !exclude_set.is_empty() {
        pairs.retain(|(k, _)| !exclude_set.contains(k.as_str()));
    }

    pairs.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    pairs.dedup();

    if pairs.is_empty() {
        parsed.set_query(None);
    } else {
        let mut serializer = url::form_urlencoded::Serializer::new(String::new());
        for (k, v) in pairs {
            serializer.append_pair(&k, &v);
        }
        parsed.set_query(Some(&serializer.finish()));
    }

    Ok(parsed.into())
}

#[cfg(test)]
mod tests {
    use super::normalize_url;

    #[test]
    fn strips_fragment_and_default_port() {
        let normalized = normalize_url("https://Example.com:443/path#a", &[], &[]).expect("should normalize");
        assert_eq!(normalized, "https://example.com/path");
    }

    #[test]
    fn sorts_params() {
        let normalized = normalize_url("https://example.com?b=2&a=1", &[], &[]).expect("should normalize");
        assert_eq!(normalized, "https://example.com/?a=1&b=2");
    }

    #[test]
    fn include_list_filters_everything_else() {
        let normalized = normalize_url(
            "https://example.com?utm_source=x&id=42",
            &["id".to_string()],
            &["utm_source".to_string()]
        )
        .expect("should normalize");

        assert_eq!(normalized, "https://example.com/?id=42");
    }

    #[test]
    fn exclude_list_applies_when_include_empty() {
        let normalized = normalize_url(
            "https://example.com?utm_source=x&id=42",
            &[],
            &["utm_source".to_string()]
        )
        .expect("should normalize");

        assert_eq!(normalized, "https://example.com/?id=42");
    }
}
