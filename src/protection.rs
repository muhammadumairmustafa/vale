//! Exact DNS-label matching. Narrow WebView2 prefilters keep unrelated
//! requests in the renderer. Recheck the parsed host before returning 204.
use std::collections::BTreeSet;
use url::Url;

pub const NETWORKS: &[&str] = &[
    "2mdn.net",
    "ad-delivery.net",
    "adform.net",
    "adnxs.com",
    "adroll.com",
    "ads-twitter.com",
    "ads.linkedin.com",
    "ads.reddit.com",
    "ads.yahoo.com",
    "adsafeprotected.com",
    "adsrvr.org",
    "adsymptotic.com",
    "adtech.de",
    "adtechus.com",
    "advertising.com",
    "amazon-adsystem.com",
    "bannerflow.com",
    "bidswitch.net",
    "bingads.com",
    "bounceexchange.com",
    "casalemedia.com",
    "contextweb.com",
    "criteo.com",
    "criteo.net",
    "demdex.net",
    "doubleclick.net",
    "exelator.com",
    "flashtalking.com",
    "googleadservices.com",
    "googlesyndication.com",
    "googletagservices.com",
    "gumgum.com",
    "indexww.com",
    "lijit.com",
    "media.net",
    "moatads.com",
    "openx.net",
    "outbrain.com",
    "popads.net",
    "prebid.org",
    "pubmatic.com",
    "quantserve.com",
    "revcontent.com",
    "rlcdn.com",
    "rubiconproject.com",
    "scorecardresearch.com",
    "serving-sys.com",
    "sharethrough.com",
    "smartadserver.com",
    "sovrn.com",
    "spotxchange.com",
    "taboola.com",
    "teads.tv",
    "technoratimedia.com",
    "tremorhub.com",
    "turn.com",
    "yieldmo.com",
    "zedo.com",
];
pub fn host(url: &str) -> Option<String> {
    let u = Url::parse(url).ok()?;
    if !matches!(u.scheme(), "http" | "https") {
        return None;
    }
    Some(u.host_str()?.trim_end_matches('.').to_owned())
}
pub fn matches_domain(host: &str, domain: &str) -> bool {
    host == domain
        || host
            .strip_suffix(domain)
            .is_some_and(|prefix| prefix.ends_with('.'))
}
#[derive(Default, Clone)]
pub struct Policy {
    pub enabled: bool,
    pub rules: BTreeSet<String>,
    pub allowed: BTreeSet<String>,
}
impl Policy {
    pub fn blocks(&self, site: &str, request: &str) -> bool {
        if !self.enabled || self.allowed.contains(site) {
            return false;
        }
        let Some(target) = host(request) else {
            return false;
        };
        NETWORKS
            .iter()
            .copied()
            .chain(self.rules.iter().map(String::as_str))
            .any(|domain| matches_domain(&target, domain) && !matches_domain(site, domain))
    }
}

/// Parse an individual DNS rule. Reject wildcard syntax, credentials, URL
/// fragments, public single labels and local paths before building a filter.
pub fn normalize_rule(input: &str) -> Option<String> {
    let s = input.trim().trim_end_matches('.');
    if s.len() > 253
        || !s.is_ascii()
        || !s.contains('.')
        || !s.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        })
    {
        return None;
    }
    let lower = s.to_ascii_lowercase();
    (!NETWORKS.contains(&lower.as_str())).then_some(lower)
}
