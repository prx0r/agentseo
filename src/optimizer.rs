use anyhow::Result;
use crate::scanner::{CodebaseScan, OptimizationGap};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationPlan {
    pub scan: CodebaseScan,
    pub gaps: Vec<OptimizationGap>,
    pub files_to_create: Vec<FileToCreate>,
    pub score_before: f64,
    pub score_after: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileToCreate {
    pub path: String,
    pub content: String,
    pub reason: String,
}

pub fn generate_plan(scan: &CodebaseScan) -> OptimizationPlan {
    let gaps = crate::scanner::analyze_gaps(scan);
    let mut files_to_create = Vec::new();

    for gap in &gaps {
        if let Some(ref file_path) = gap.file_to_create {
            let content = match file_path.as_str() {
                "llms.txt" => generate_llms_txt(scan),
                "docs/openapi.json" => generate_openapi(scan),
                "docs/mcp.md" => generate_mcp_docs(scan),
                "docs/api.md" => generate_api_docs(scan),
                "static/robots.txt" => generate_robots_txt(scan),
                "static/sitemap.xml" => generate_sitemap(scan),
                _ => continue,
            };
            files_to_create.push(FileToCreate {
                path: file_path.clone(),
                content,
                reason: gap.description.clone(),
            });
        }
    }

    let score_before = scan.score;
    let score_after = (scan.score + (gaps.len() as f64 * 0.05)).min(1.0);

    OptimizationPlan {
        scan: scan.clone(),
        gaps,
        files_to_create,
        score_before,
        score_after,
    }
}

fn generate_llms_txt(scan: &CodebaseScan) -> String {
    let name = scan.path.split('/').last().unwrap_or("project");
    format!(r#"# {name}

> Agent-optimized project with structured output, MCP tools, and provenance metadata.

## What it does

This project provides tools and APIs for agent consumption with structured output.

## Quick start

```bash
# CLI usage
{name} --help
```

## MCP Tools

This project exposes an MCP server with task-level tools.

## API

REST API with OpenAPI 3.2 specification.

## Links

- [GitHub](https://github.com/{name})
- [API Documentation](/docs/api.md)
- [MCP Documentation](/docs/mcp.md)
"#)
}

fn generate_openapi(scan: &CodebaseScan) -> String {
    let name = scan.path.split('/').last().unwrap_or("project");
    format!(r#"{{
  "openapi": "3.2.0",
  "info": {{
    "title": "{name} API",
    "version": "1.0.0",
    "description": "Agent-optimized API with structured output"
  }},
  "paths": {{
    "/v1/health": {{
      "get": {{
        "operationId": "healthCheck",
        "summary": "Health check endpoint",
        "responses": {{
          "200": {{
            "description": "Healthy",
            "content": {{
              "application/json": {{
                "schema": {{
                  "type": "object",
                  "properties": {{
                    "status": {{ "type": "string" }},
                    "timestamp": {{ "type": "string", "format": "date-time" }}
                  }}
                }}
              }}
            }}
          }}
        }}
      }}
    }}
  }},
  "components": {{
    "schemas": {{
      "ErrorResponse": {{
        "type": "object",
        "properties": {{
          "error": {{
            "type": "object",
            "properties": {{
              "code": {{ "type": "string" }},
              "message": {{ "type": "string" }},
              "retryable": {{ "type": "boolean" }},
              "retry_after_ms": {{ "type": "integer" }}
            }}
          }}
        }}
      }}
    }}
  }}
}}"#)
}

fn generate_mcp_docs(scan: &CodebaseScan) -> String {
    let name = scan.path.split('/').last().unwrap_or("project");
    format!(r#"# {name} MCP Server

## Tools

### health_check

Check service health.

**Input:**

```json
{{}}
```

**Output:**

```json
{{
  "status": "healthy",
  "timestamp": "2026-08-21T12:00:00Z"
}}
```

## Annotations

```json
{{
  "readOnlyHint": true,
  "destructiveHint": false,
  "idempotentHint": true,
  "openWorldHint": true
}}
```
"#)
}

fn generate_api_docs(scan: &CodebaseScan) -> String {
    let name = scan.path.split('/').last().unwrap_or("project");
    format!(r#"# {name} API

## Endpoints

### GET /v1/health

Health check endpoint.

**Response:**

```json
{{
  "status": "healthy",
  "timestamp": "2026-08-21T12:00:00Z"
}}
```

## Error responses

```json
{{
  "error": {{
    "code": "ERROR_CODE",
    "message": "Description",
    "retryable": false,
    "retry_after_ms": 1000
  }}
}}
```
"#)
}

fn generate_robots_txt(_scan: &CodebaseScan) -> String {
    r#"User-agent: *
Allow: /

User-agent: GPTBot
Allow: /

User-agent: ChatGPT-User
Allow: /

User-agent: OAI-SearchBot
Allow: /

User-agent: Google-Extended
Allow: /

User-agent: anthropic-ai
Allow: /

User-agent: ClaudeBot
Allow: /
"#.to_string()
}

fn generate_sitemap(scan: &CodebaseScan) -> String {
    let name = scan.path.split('/').last().unwrap_or("project");
    format!(r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
  <url>
    <loc>https://{name}.dev/</loc>
    <lastmod>2026-08-21</lastmod>
    <changefreq>weekly</changefreq>
    <priority>1.0</priority>
  </url>
  <url>
    <loc>https://{name}.dev/docs/api</loc>
    <lastmod>2026-08-21</lastmod>
    <changefreq>monthly</changefreq>
    <priority>0.8</priority>
  </url>
  <url>
    <loc>https://{name}.dev/docs/mcp</loc>
    <lastmod>2026-08-21</lastmod>
    <changefreq>monthly</changefreq>
    <priority>0.8</priority>
  </url>
</urlset>"#)
}

pub fn apply_plan(plan: &OptimizationPlan, dry_run: bool) -> Result<Vec<AppliedOptimization>> {
    let mut applied = Vec::new();

    for file in &plan.files_to_create {
        let path = Path::new(&plan.scan.path).join(&file.path);

        if dry_run {
            applied.push(AppliedOptimization {
                file: file.path.clone(),
                action: "would_create".into(),
                reason: file.reason.clone(),
            });
        } else {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(&path, &file.content)?;
            applied.push(AppliedOptimization {
                file: file.path.clone(),
                action: "created".into(),
                reason: file.reason.clone(),
            });
        }
    }

    Ok(applied)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedOptimization {
    pub file: String,
    pub action: String,
    pub reason: String,
}

pub fn generate_report(plan: &OptimizationPlan, applied: &[AppliedOptimization]) -> String {
    let gaps: Vec<serde_json::Value> = plan.gaps.iter().map(|g| {
        serde_json::json!({
            "id": g.id,
            "category": g.category,
            "title": g.title,
            "severity": g.severity,
            "description": g.description
        })
    }).collect();

    let optimizations: Vec<serde_json::Value> = applied.iter().map(|opt| {
        serde_json::json!({
            "file": opt.file,
            "action": opt.action,
            "reason": opt.reason
        })
    }).collect();

    let output = serde_json::json!({
        "product": plan.scan.path,
        "language": plan.scan.language,
        "score_before": plan.score_before,
        "score_after": plan.score_after,
        "gaps_found": plan.gaps.len(),
        "files_created": applied.len(),
        "optimizations": optimizations,
        "gaps": gaps
    });

    serde_json::to_string_pretty(&output).unwrap_or_default()
}
