use crate::checks::{Check, CheckResult, CheckStatus};
use anyhow::Result;
use reqwest::Client;
use scraper::Html;
use std::time::Duration;
use url::Url;

pub struct Scanner {
    client: Client,
}

impl Scanner {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("AgentSEO-Scanner/0.1")
            .build()
            .unwrap();

        Self { client }
    }

    pub async fn scan(&self, url: &str) -> Result<Vec<CheckResult>> {
        let parsed_url = Url::parse(url)?;
        let base_url = format!("{}://{}", parsed_url.scheme(), parsed_url.host_str().unwrap_or(""));

        let mut results = Vec::new();

        // Fetch main page
        let resp = self.client.get(url).send().await?;
        let status = resp.status();
        let headers = resp.headers().clone();
        let html_text = resp.text().await?;

        // Check HTTPS
        results.push(self.check_https(&parsed_url));

        // Check security headers
        results.push(self.check_hsts(&headers));

        // Check HTML size
        results.push(self.check_html_size(&html_text));

        // Parse HTML
        let document = Html::parse_document(&html_text);

        // Check semantic HTML
        results.push(self.check_semantic_html(&document));

        // Check form labels
        results.push(self.check_form_labels(&document));

        // Check meta dates
        results.push(self.check_meta_dates(&document));

        // Check canonical URL
        results.push(self.check_canonical(&document, url));

        // Check meta title
        results.push(self.check_meta_title(&document));

        // Check meta description
        results.push(self.check_meta_description(&document));

        // Check headings
        results.push(self.check_headings(&document));

        // Check robots.txt
        results.push(self.check_robots_txt(&base_url).await);

        // Check sitemap
        results.push(self.check_sitemap(&base_url).await);

        // Check llms.txt
        results.push(self.check_llms_txt(&base_url).await);

        // Check OpenAPI
        results.push(self.check_openapi(&base_url).await);

        // Check MCP
        results.push(self.check_mcp(&base_url).await);

        Ok(results)
    }

    fn check_https(&self, url: &Url) -> CheckResult {
        let pass = url.scheme() == "https";
        CheckResult {
            check_id: "security-https".into(),
            status: if pass { CheckStatus::Pass } else { CheckStatus::Fail },
            message: if pass { "Site uses HTTPS".into() } else { "Site does not use HTTPS".into() },
            evidence: Some(url.scheme().to_string()),
            score: if pass { 1.0 } else { 0.0 },
        }
    }

    fn check_hsts(&self, headers: &reqwest::header::HeaderMap) -> CheckResult {
        let pass = headers.contains_key("strict-transport-security");
        CheckResult {
            check_id: "security-hsts".into(),
            status: if pass { CheckStatus::Pass } else { CheckStatus::Warn },
            message: if pass { "HSTS header present".into() } else { "HSTS header missing".into() },
            evidence: headers.get("strict-transport-security").and_then(|v| v.to_str().ok()).map(String::from),
            score: if pass { 1.0 } else { 0.5 },
        }
    }

    fn check_html_size(&self, html: &str) -> CheckResult {
        let size_kb = html.len() as f64 / 1024.0;
        let pass = size_kb < 50.0;
        CheckResult {
            check_id: "perf-html-size".into(),
            status: if pass { CheckStatus::Pass } else { CheckStatus::Warn },
            message: format!("HTML size: {:.1}KB", size_kb),
            evidence: Some(format!("{:.1}KB", size_kb)),
            score: if pass { 1.0 } else if size_kb < 100.0 { 0.5 } else { 0.0 },
        }
    }

    fn check_semantic_html(&self, doc: &Html) -> CheckResult {
        let semantic_tags = ["article", "nav", "main", "section", "header", "footer", "aside"];
        let mut semantic_count = 0;
        for tag in &semantic_tags {
            semantic_count += doc.select(&scraper::Selector::parse(tag).unwrap()).count();
        }

        let div_count = doc.select(&scraper::Selector::parse("div").unwrap()).count();
        let ratio = if div_count > 0 { semantic_count as f64 / div_count as f64 } else { 1.0 };
        let pass = ratio > 0.1 || semantic_count > 3;

        CheckResult {
            check_id: "html-semantic".into(),
            status: if pass { CheckStatus::Pass } else { CheckStatus::Warn },
            message: format!("{} semantic elements, {} divs", semantic_count, div_count),
            evidence: Some(format!("semantic:{}, divs:{}", semantic_count, div_count)),
            score: if pass { 1.0 } else { 0.5 },
        }
    }

    fn check_form_labels(&self, doc: &Html) -> CheckResult {
        let inputs = doc.select(&scraper::Selector::parse("input").unwrap()).count();
        let labels = doc.select(&scraper::Selector::parse("label").unwrap()).count();

        if inputs == 0 {
            return CheckResult {
                check_id: "html-form-labels".into(),
                status: CheckStatus::Skip,
                message: "No forms found".into(),
                evidence: None,
                score: 1.0,
            };
        }

        let pass = labels >= inputs;
        CheckResult {
            check_id: "html-form-labels".into(),
            status: if pass { CheckStatus::Pass } else { CheckStatus::Warn },
            message: format!("{} inputs, {} labels", inputs, labels),
            evidence: Some(format!("inputs:{}, labels:{}", inputs, labels)),
            score: if pass { 1.0 } else { 0.5 },
        }
    }

    fn check_meta_dates(&self, doc: &Html) -> CheckResult {
        let has_date_published = doc.select(&scraper::Selector::parse("meta[property='article:published_time']").unwrap()).count() > 0
            || doc.select(&scraper::Selector::parse("meta[name='date']").unwrap()).count() > 0;
        let has_date_modified = doc.select(&scraper::Selector::parse("meta[property='article:modified_time']").unwrap()).count() > 0
            || doc.select(&scraper::Selector::parse("meta[name='last-modified']").unwrap()).count() > 0;

        let pass = has_date_published && has_date_modified;
        CheckResult {
            check_id: "html-meta-dates".into(),
            status: if pass { CheckStatus::Pass } else if has_date_published { CheckStatus::Warn } else { CheckStatus::Fail },
            message: if pass { "Both datePublished and dateModified present".into() }
                     else if has_date_published { "Only datePublished present".into() }
                     else { "No meta dates found".into() },
            evidence: None,
            score: if pass { 1.0 } else if has_date_published { 0.5 } else { 0.0 },
        }
    }

    fn check_canonical(&self, doc: &Html, _current_url: &str) -> CheckResult {
        let canonical = doc.select(&scraper::Selector::parse("link[rel='canonical']").unwrap())
            .next()
            .and_then(|el| el.value().attr("href").map(String::from));

        let pass = canonical.is_some();
        CheckResult {
            check_id: "html-canonical".into(),
            status: if pass { CheckStatus::Pass } else { CheckStatus::Warn },
            message: if let Some(ref c) = canonical { format!("Canonical: {}", c) } else { "No canonical URL found".into() },
            evidence: canonical,
            score: if pass { 1.0 } else { 0.5 },
        }
    }

    fn check_meta_title(&self, doc: &Html) -> CheckResult {
        let title = doc.select(&scraper::Selector::parse("title").unwrap())
            .next()
            .map(|el| el.text().collect::<String>());

        let pass = title.as_ref().map_or(false, |t| !t.is_empty() && t.len() > 5);
        CheckResult {
            check_id: "seo-meta-title".into(),
            status: if pass { CheckStatus::Pass } else { CheckStatus::Fail },
            message: if let Some(ref t) = title { format!("Title: {}", t) } else { "No title tag found".into() },
            evidence: title,
            score: if pass { 1.0 } else { 0.0 },
        }
    }

    fn check_meta_description(&self, doc: &Html) -> CheckResult {
        let description = doc.select(&scraper::Selector::parse("meta[name='description']").unwrap())
            .next()
            .and_then(|el| el.value().attr("content").map(String::from));

        let pass = description.as_ref().map_or(false, |d| !d.is_empty() && d.len() > 20);
        CheckResult {
            check_id: "seo-meta-description".into(),
            status: if pass { CheckStatus::Pass } else { CheckStatus::Fail },
            message: if let Some(ref d) = description { format!("Description: {}...", &d[..50.min(d.len())]) } else { "No meta description found".into() },
            evidence: description,
            score: if pass { 1.0 } else { 0.0 },
        }
    }

    fn check_headings(&self, doc: &Html) -> CheckResult {
        let h1_count = doc.select(&scraper::Selector::parse("h1").unwrap()).count();
        let pass = h1_count == 1;
        CheckResult {
            check_id: "seo-headings".into(),
            status: if pass { CheckStatus::Pass } else if h1_count > 1 { CheckStatus::Warn } else { CheckStatus::Fail },
            message: format!("{} h1 tags found", h1_count),
            evidence: Some(h1_count.to_string()),
            score: if pass { 1.0 } else { 0.5 },
        }
    }

    async fn check_robots_txt(&self, base_url: &str) -> CheckResult {
        let url = format!("{}/robots.txt", base_url);
        match self.client.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                let text = resp.text().await.unwrap_or_default();
                let has_disallow_all = text.contains("Disallow: /");
                CheckResult {
                    check_id: "agent-robots-txt".into(),
                    status: if has_disallow_all { CheckStatus::Fail } else { CheckStatus::Pass },
                    message: if has_disallow_all { "robots.txt blocks all crawlers".into() } else { "robots.txt allows crawlers".into() },
                    evidence: Some(text.chars().take(500).collect()),
                    score: if has_disallow_all { 0.0 } else { 1.0 },
                }
            }
            _ => CheckResult {
                check_id: "agent-robots-txt".into(),
                status: CheckStatus::Warn,
                message: "No robots.txt found".into(),
                evidence: None,
                score: 0.5,
            },
        }
    }

    async fn check_sitemap(&self, base_url: &str) -> CheckResult {
        let url = format!("{}/sitemap.xml", base_url);
        match self.client.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                let text = resp.text().await.unwrap_or_default();
                let has_lastmod = text.contains("lastmod");
                CheckResult {
                    check_id: "agent-sitemap".into(),
                    status: if has_lastmod { CheckStatus::Pass } else { CheckStatus::Warn },
                    message: if has_lastmod { "Sitemap with lastmod found".into() } else { "Sitemap found but no lastmod".into() },
                    evidence: Some(text.chars().take(500).collect()),
                    score: if has_lastmod { 1.0 } else { 0.5 },
                }
            }
            _ => CheckResult {
                check_id: "agent-sitemap".into(),
                status: CheckStatus::Fail,
                message: "No sitemap.xml found".into(),
                evidence: None,
                score: 0.0,
            },
        }
    }

    async fn check_llms_txt(&self, base_url: &str) -> CheckResult {
        let url = format!("{}/llms.txt", base_url);
        match self.client.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                let text = resp.text().await.unwrap_or_default();
                CheckResult {
                    check_id: "html-llms-txt".into(),
                    status: CheckStatus::Pass,
                    message: "llms.txt found".into(),
                    evidence: Some(text.chars().take(500).collect()),
                    score: 1.0,
                }
            }
            _ => CheckResult {
                check_id: "html-llms-txt".into(),
                status: CheckStatus::Fail,
                message: "No llms.txt found".into(),
                evidence: None,
                score: 0.0,
            },
        }
    }

    async fn check_openapi(&self, base_url: &str) -> CheckResult {
        let url = format!("{}/openapi.json", base_url);
        match self.client.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                let text = resp.text().await.unwrap_or_default();
                let is_valid_json = serde_json::from_str::<serde_json::Value>(&text).is_ok();
                CheckResult {
                    check_id: "api-openapi".into(),
                    status: if is_valid_json { CheckStatus::Pass } else { CheckStatus::Warn },
                    message: if is_valid_json { "OpenAPI spec found".into() } else { "openapi.json exists but invalid JSON".into() },
                    evidence: Some(text.chars().take(500).collect()),
                    score: if is_valid_json { 1.0 } else { 0.5 },
                }
            }
            _ => CheckResult {
                check_id: "api-openapi".into(),
                status: CheckStatus::Fail,
                message: "No openapi.json found".into(),
                evidence: None,
                score: 0.0,
            },
        }
    }

    async fn check_mcp(&self, base_url: &str) -> CheckResult {
        let url = format!("{}/mcp", base_url);
        match self.client.get(&url).send().await {
            Ok(resp) if resp.status().is_success() => {
                CheckResult {
                    check_id: "mcp-exists".into(),
                    status: CheckStatus::Pass,
                    message: "MCP endpoint found".into(),
                    evidence: None,
                    score: 1.0,
                }
            }
            _ => CheckResult {
                check_id: "mcp-exists".into(),
                status: CheckStatus::Fail,
                message: "No MCP endpoint found".into(),
                evidence: None,
                score: 0.0,
            },
        }
    }
}
