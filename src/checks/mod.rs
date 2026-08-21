use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Check {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: CheckCategory,
    pub severity: Severity,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CheckCategory {
    Html,
    JavaScript,
    Assets,
    Caching,
    Api,
    Mcp,
    Seo,
    Agent,
    Performance,
    Security,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Severity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckResult {
    pub check_id: String,
    pub status: CheckStatus,
    pub message: String,
    pub evidence: Option<String>,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CheckStatus {
    Pass,
    Fail,
    Warn,
    Skip,
    Error,
}

pub fn all_checks() -> Vec<Check> {
    vec![
        Check {
            id: "html-static-first".into(),
            name: "Static-first HTML".into(),
            description: "Content should be served as static HTML from the edge, not generated on every request".into(),
            category: CheckCategory::Html,
            severity: Severity::Critical,
        },
        Check {
            id: "html-semantic".into(),
            name: "Semantic HTML".into(),
            description: "Use semantic elements (article, nav, main, form, button, input) instead of divs".into(),
            category: CheckCategory::Html,
            severity: Severity::High,
        },
        Check {
            id: "html-accessibility".into(),
            name: "Accessibility tree".into(),
            description: "Complete accessibility tree with proper ARIA labels for agent operability".into(),
            category: CheckCategory::Html,
            severity: Severity::High,
        },
        Check {
            id: "html-form-labels".into(),
            name: "Form labels".into(),
            description: "All form inputs should have associated labels for agent operability".into(),
            category: CheckCategory::Html,
            severity: Severity::High,
        },
        Check {
            id: "html-meta-dates".into(),
            name: "Meta dates".into(),
            description: "datePublished and dateModified meta tags should exist and be accurate".into(),
            category: CheckCategory::Seo,
            severity: Severity::High,
        },
        Check {
            id: "html-llms-txt".into(),
            name: "llms.txt".into(),
            description: "/llms.txt should exist for agent discovery".into(),
            category: CheckCategory::Agent,
            severity: Severity::Medium,
        },
        Check {
            id: "html-canonical".into(),
            name: "Canonical URL".into(),
            description: "Pages should have canonical URLs to prevent duplicate content issues".into(),
            category: CheckCategory::Seo,
            severity: Severity::High,
        },
        Check {
            id: "js-bundle-size".into(),
            name: "JS bundle size".into(),
            description: "Initial JS bundle should be under 50KB gzipped".into(),
            category: CheckCategory::JavaScript,
            severity: Severity::High,
        },
        Check {
            id: "js-minimal".into(),
            name: "Minimal JavaScript".into(),
            description: "Use vanilla TypeScript where sufficient; reactive framework only when warranted".into(),
            category: CheckCategory::JavaScript,
            severity: Severity::Medium,
        },
        Check {
            id: "js-web-worker".into(),
            name: "Web Workers".into(),
            description: "Heavy computation (generation, parsing, ML, clustering) should run in Web Workers".into(),
            category: CheckCategory::JavaScript,
            severity: Severity::Medium,
        },
        Check {
            id: "assets-immutable".into(),
            name: "Immutable assets".into(),
            description: "Static assets should have Cache-Control: public,max-age=31536000,immutable".into(),
            category: CheckCategory::Assets,
            severity: Severity::High,
        },
        Check {
            id: "assets-compression".into(),
            name: "Brotli/gzip compression".into(),
            description: "HTML, CSS, JS, JSON should be compressed".into(),
            category: CheckCategory::Assets,
            severity: Severity::High,
        },
        Check {
            id: "assets-critical-css".into(),
            name: "Critical CSS".into(),
            description: "Initial CSS should be under 20KB gzipped".into(),
            category: CheckCategory::Assets,
            severity: Severity::Medium,
        },
        Check {
            id: "assets-lazy-load".into(),
            name: "Lazy loading".into(),
            description: "Noncritical code (charts, editors, AI modules) should be lazy-loaded".into(),
            category: CheckCategory::Assets,
            severity: Severity::Medium,
        },
        Check {
            id: "cache-browser".into(),
            name: "Browser caching".into(),
            description: "Appropriate Cache-Control headers for different content types".into(),
            category: CheckCategory::Caching,
            severity: Severity::High,
        },
        Check {
            id: "cache-cdn".into(),
            name: "CDN caching".into(),
            description: "Static assets and API responses should be cacheable at CDN edge".into(),
            category: CheckCategory::Caching,
            severity: Severity::Medium,
        },
        Check {
            id: "api-batch".into(),
            name: "Batch endpoints".into(),
            description: "API should support batch operations (accept N objects in one request)".into(),
            category: CheckCategory::Api,
            severity: Severity::High,
        },
        Check {
            id: "api-structured-errors".into(),
            name: "Structured errors".into(),
            description: "API errors should include code, message, retryable flag, and retry_after_ms".into(),
            category: CheckCategory::Api,
            severity: Severity::High,
        },
        Check {
            id: "api-openapi".into(),
            name: "OpenAPI spec".into(),
            description: "API should have an OpenAPI 3.x specification at /openapi.json".into(),
            category: CheckCategory::Api,
            severity: Severity::High,
        },
        Check {
            id: "api-pagination".into(),
            name: "Cursor pagination".into(),
            description: "List endpoints should use cursor-based pagination, not offset".into(),
            category: CheckCategory::Api,
            severity: Severity::Medium,
        },
        Check {
            id: "api-idempotency".into(),
            name: "Idempotency keys".into(),
            description: "Write endpoints should support idempotency keys".into(),
            category: CheckCategory::Api,
            severity: Severity::Medium,
        },
        Check {
            id: "mcp-exists".into(),
            name: "MCP server".into(),
            description: "Product should expose an MCP server for agent tool access".into(),
            category: CheckCategory::Mcp,
            severity: Severity::High,
        },
        Check {
            id: "mcp-task-tools".into(),
            name: "Task-level tools".into(),
            description: "MCP tools should be task-level (search_domains) not implementation-level (generate_words)".into(),
            category: CheckCategory::Mcp,
            severity: Severity::Critical,
        },
        Check {
            id: "mcp-strict-schemas".into(),
            name: "Strict schemas".into(),
            description: "MCP tools should use strict JSON Schema with enums, not free-form strings".into(),
            category: CheckCategory::Mcp,
            severity: Severity::High,
        },
        Check {
            id: "mcp-stable-order".into(),
            name: "Stable tool order".into(),
            description: "MCP tool catalog should maintain deterministic ordering for prompt caching".into(),
            category: CheckCategory::Mcp,
            severity: Severity::Medium,
        },
        Check {
            id: "mcp-provenance".into(),
            name: "Provenance metadata".into(),
            description: "Factual outputs should include source, verification method, timestamps, confidence".into(),
            category: CheckCategory::Mcp,
            severity: Severity::High,
        },
        Check {
            id: "agent-robots-txt".into(),
            name: "Crawler access".into(),
            description: "robots.txt should allow search and agent crawlers (OAI-SearchBot, etc.)".into(),
            category: CheckCategory::Agent,
            severity: Severity::High,
        },
        Check {
            id: "agent-sitemap".into(),
            name: "Sitemap".into(),
            description: "sitemap.xml should exist with accurate lastmod timestamps".into(),
            category: CheckCategory::Agent,
            severity: Severity::High,
        },
        Check {
            id: "agent-structured-data".into(),
            name: "Structured data".into(),
            description: "Pages should use JSON-LD or microdata for machine-readable content".into(),
            category: CheckCategory::Agent,
            severity: Severity::High,
        },
        Check {
            id: "agent-webmcp".into(),
            name: "WebMCP metadata".into(),
            description: "Important browser actions should expose WebMCP toolname/tooldescription attributes".into(),
            category: CheckCategory::Agent,
            severity: Severity::Medium,
        },
        Check {
            id: "perf-lcp".into(),
            name: "LCP".into(),
            description: "Largest Contentful Paint should be under 1.5s at p75".into(),
            category: CheckCategory::Performance,
            severity: Severity::Critical,
        },
        Check {
            id: "perf-inp".into(),
            name: "INP".into(),
            description: "Interaction to Next Paint should be under 100ms at p75".into(),
            category: CheckCategory::Performance,
            severity: Severity::Critical,
        },
        Check {
            id: "perf-cls".into(),
            name: "CLS".into(),
            description: "Cumulative Layout Shift should be under 0.05".into(),
            category: CheckCategory::Performance,
            severity: Severity::Critical,
        },
        Check {
            id: "perf-ttfb".into(),
            name: "TTFB".into(),
            description: "Time to First Byte should be under 50ms for cached content".into(),
            category: CheckCategory::Performance,
            severity: Severity::High,
        },
        Check {
            id: "perf-html-size".into(),
            name: "HTML size".into(),
            description: "Initial HTML should be under 50KB gzipped".into(),
            category: CheckCategory::Performance,
            severity: Severity::Medium,
        },
        Check {
            id: "security-https".into(),
            name: "HTTPS".into(),
            description: "Site should be served over HTTPS".into(),
            category: CheckCategory::Security,
            severity: Severity::Critical,
        },
        Check {
            id: "security-hsts".into(),
            name: "HSTS".into(),
            description: "Should have Strict-Transport-Security header".into(),
            category: CheckCategory::Security,
            severity: Severity::High,
        },
        Check {
            id: "seo-meta-title".into(),
            name: "Meta title".into(),
            description: "Pages should have unique, descriptive title tags".into(),
            category: CheckCategory::Seo,
            severity: Severity::High,
        },
        Check {
            id: "seo-meta-description".into(),
            name: "Meta description".into(),
            description: "Pages should have unique meta descriptions".into(),
            category: CheckCategory::Seo,
            severity: Severity::High,
        },
        Check {
            id: "seo-headings".into(),
            name: "Heading structure".into(),
            description: "Pages should have proper heading hierarchy (h1 → h2 → h3)".into(),
            category: CheckCategory::Seo,
            severity: Severity::Medium,
        },
    ]
}

pub fn get_check(id: &str) -> Option<Check> {
    all_checks().into_iter().find(|c| c.id == id)
}

pub fn checks_by_category(category: &CheckCategory) -> Vec<Check> {
    all_checks()
        .into_iter()
        .filter(|c| c.category == *category)
        .collect()
}
