use anyhow::Result;
use serde::{Deserialize, Serialize};
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodebaseScan {
    pub path: String,
    pub language: Option<String>,
    pub has_llms_txt: bool,
    pub has_readme: bool,
    pub has_openapi: bool,
    pub has_mcp_docs: bool,
    pub has_api_docs: bool,
    pub has_robots_txt: bool,
    pub has_sitemap: bool,
    pub has_structured_errors: bool,
    pub has_provenance: bool,
    pub has_batch_ops: bool,
    pub has_json_output: bool,
    pub has_cli: bool,
    pub has_mcp_server: bool,
    pub has_tests: bool,
    pub has_ci: bool,
    pub files: Vec<String>,
    pub score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationGap {
    pub id: String,
    pub category: String,
    pub title: String,
    pub description: String,
    pub severity: String,
    pub file_to_create: Option<String>,
}

pub fn scan_codebase(path: &str) -> Result<CodebaseScan> {
    let mut has_llms_txt = false;
    let mut has_readme = false;
    let mut has_openapi = false;
    let mut has_mcp_docs = false;
    let mut has_api_docs = false;
    let mut has_robots_txt = false;
    let mut has_sitemap = false;
    let mut has_structured_errors = false;
    let mut has_provenance = false;
    let mut has_batch_ops = false;
    let mut has_json_output = false;
    let mut has_cli = false;
    let mut has_mcp_server = false;
    let mut has_tests = false;
    let mut has_ci = false;
    let mut files = Vec::new();
    let mut language = None;

    for entry in WalkDir::new(path).into_iter().filter_map(|e| e.ok()) {
        let file_name = entry.file_name().to_string_lossy().to_string();
        let relative = entry.path().strip_prefix(path).unwrap_or(entry.path()).to_string_lossy().to_string();

        if entry.file_type().is_file() {
            files.push(relative.clone());

            // Detect language
            if language.is_none() {
                if entry.path().extension().map_or(false, |e| e == "rs") {
                    language = Some("rust".into());
                } else if entry.path().extension().map_or(false, |e| e == "ts" || e == "js") {
                    language = Some("typescript".into());
                } else if entry.path().extension().map_or(false, |e| e == "py") {
                    language = Some("python".into());
                } else if entry.path().extension().map_or(false, |e| e == "go") {
                    language = Some("go".into());
                }
            }

            match file_name.as_str() {
                "llms.txt" => has_llms_txt = true,
                "README.md" | "readme.md" => has_readme = true,
                "openapi.json" | "openapi.yaml" | "openapi.yml" => has_openapi = true,
                "robots.txt" => has_robots_txt = true,
                "sitemap.xml" => has_sitemap = true,
                _ => {}
            }

            if relative.contains("mcp") || relative.contains("MCP") {
                has_mcp_docs = true;
            }
            if relative.contains("api") && (relative.ends_with(".md") || relative.ends_with(".json")) {
                has_api_docs = true;
            }
            if relative.contains("test") || relative.contains("spec") {
                has_tests = true;
            }
            if relative.contains(".github") || relative.contains("ci") || relative.contains(".gitlab-ci") {
                has_ci = true;
            }
            if relative.contains("mcp") && (relative.ends_with(".rs") || relative.ends_with(".ts") || relative.ends_with(".py") || relative.ends_with(".go")) {
                has_mcp_server = true;
            }
            if file_name.contains("cli") || file_name.contains("main") || file_name.contains("bin") {
                has_cli = true;
            }
        }

        // Check file contents
        if entry.file_type().is_file() {
            if let Ok(content) = std::fs::read_to_string(entry.path()) {
                if content.contains("retryable") || content.contains("retry_after") {
                    has_structured_errors = true;
                }
                if content.contains("verified_at") || content.contains("provenance") || content.contains("schema_version") {
                    has_provenance = true;
                }
                if content.contains("batch") || content.contains("bulk") {
                    has_batch_ops = true;
                }
                if content.contains("json") || content.contains("serde_json") || content.contains("JSON") {
                    has_json_output = true;
                }
            }
        }
    }

    let mut score = 0.0;
    if has_llms_txt { score += 0.15; }
    if has_readme { score += 0.1; }
    if has_openapi { score += 0.15; }
    if has_mcp_docs { score += 0.1; }
    if has_api_docs { score += 0.1; }
    if has_robots_txt { score += 0.05; }
    if has_sitemap { score += 0.05; }
    if has_structured_errors { score += 0.1; }
    if has_provenance { score += 0.1; }
    if has_batch_ops { score += 0.05; }
    if has_json_output { score += 0.05; }
    if has_mcp_server { score += 0.1; }

    Ok(CodebaseScan {
        path: path.to_string(),
        language,
        has_llms_txt,
        has_readme,
        has_openapi,
        has_mcp_docs,
        has_api_docs,
        has_robots_txt,
        has_sitemap,
        has_structured_errors,
        has_provenance,
        has_batch_ops,
        has_json_output,
        has_cli,
        has_mcp_server,
        has_tests,
        has_ci,
        files,
        score,
    })
}

pub fn analyze_gaps(scan: &CodebaseScan) -> Vec<OptimizationGap> {
    let mut gaps = Vec::new();

    if !scan.has_llms_txt {
        gaps.push(OptimizationGap {
            id: "GAP-001".into(),
            category: "agent-discovery".into(),
            title: "Add llms.txt".into(),
            description: "Create llms.txt with product description, tools, API, and links for agent discovery".into(),
            severity: "critical".into(),
            file_to_create: Some("llms.txt".into()),
        });
    }

    if !scan.has_openapi {
        gaps.push(OptimizationGap {
            id: "GAP-002".into(),
            category: "api-specification".into(),
            title: "Add OpenAPI spec".into(),
            description: "Create docs/openapi.json with API schema for machine-readable discovery".into(),
            severity: "high".into(),
            file_to_create: Some("docs/openapi.json".into()),
        });
    }

    if !scan.has_mcp_docs {
        gaps.push(OptimizationGap {
            id: "GAP-003".into(),
            category: "mcp-design".into(),
            title: "Add MCP documentation".into(),
            description: "Create docs/mcp.md with tool definitions, schemas, and annotations".into(),
            severity: "high".into(),
            file_to_create: Some("docs/mcp.md".into()),
        });
    }

    if !scan.has_api_docs {
        gaps.push(OptimizationGap {
            id: "GAP-004".into(),
            category: "agent-documentation".into(),
            title: "Add API documentation".into(),
            description: "Create docs/api.md with endpoint specs, request/response schemas".into(),
            severity: "high".into(),
            file_to_create: Some("docs/api.md".into()),
        });
    }

    if !scan.has_structured_errors {
        gaps.push(OptimizationGap {
            id: "GAP-005".into(),
            category: "structured-errors".into(),
            title: "Add structured error responses".into(),
            description: "Implement error format: { code, message, retryable, retry_after_ms }".into(),
            severity: "high".into(),
            file_to_create: None,
        });
    }

    if !scan.has_provenance {
        gaps.push(OptimizationGap {
            id: "GAP-006".into(),
            category: "provenance".into(),
            title: "Add provenance metadata".into(),
            description: "Add verification_method, confidence, checked_at, schema_version to outputs".into(),
            severity: "high".into(),
            file_to_create: None,
        });
    }

    if !scan.has_robots_txt {
        gaps.push(OptimizationGap {
            id: "GAP-007".into(),
            category: "crawler-access".into(),
            title: "Add robots.txt".into(),
            description: "Create robots.txt allowing search and agent crawlers".into(),
            severity: "medium".into(),
            file_to_create: Some("static/robots.txt".into()),
        });
    }

    if !scan.has_sitemap {
        gaps.push(OptimizationGap {
            id: "GAP-008".into(),
            category: "crawler-access".into(),
            title: "Add sitemap.xml".into(),
            description: "Create sitemap.xml with accurate lastmod timestamps".into(),
            severity: "medium".into(),
            file_to_create: Some("static/sitemap.xml".into()),
        });
    }

    if !scan.has_batch_ops {
        gaps.push(OptimizationGap {
            id: "GAP-009".into(),
            category: "batch-operations".into(),
            title: "Add batch operations".into(),
            description: "Support multiple items in a single API/MCP call".into(),
            severity: "medium".into(),
            file_to_create: None,
        });
    }

    gaps
}
