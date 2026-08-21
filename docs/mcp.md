# AgentSEO MCP Server

## Transport

Standard I/O (stdio) for local integration, SSE for remote.

## Tools

### scan_codebase

Scan a codebase for agent-optimization gaps.

**Input:**

```json
{
  "path": "/path/to/project"
}
```

**Output:**

```json
{
  "path": "/path/to/project",
  "language": "rust",
  "has_llms_txt": false,
  "has_readme": true,
  "has_openapi": false,
  "has_mcp_docs": false,
  "has_api_docs": false,
  "has_robots_txt": false,
  "has_sitemap": false,
  "has_structured_errors": false,
  "has_provenance": false,
  "has_batch_ops": false,
  "has_json_output": true,
  "has_mcp_server": false,
  "score": 0.45,
  "files": ["src/main.rs", "Cargo.toml"]
}
```

### analyze_gaps

Analyze gaps and generate optimization plan.

**Input:**

```json
{
  "scan": { "..." : "CodebaseScan object" }
}
```

**Output:**

```json
{
  "gaps": [
    {
      "id": "GAP-001",
      "category": "agent-discovery",
      "title": "Add llms.txt",
      "description": "Create llms.txt with product description, tools, API, and links for agent discovery",
      "severity": "critical",
      "file_to_create": "llms.txt"
    }
  ],
  "files_to_create": [
    {
      "path": "llms.txt",
      "content": "# Project...",
      "reason": "Agent discovery entry point"
    }
  ],
  "score_before": 0.45,
  "score_after": 0.85
}
```

### generate_optimizations

Create missing agent-optimized files.

**Input:**

```json
{
  "plan": { "..." : "OptimizationPlan object" }
}
```

**Output:**

```json
{
  "files": [
    {
      "path": "llms.txt",
      "content": "# Project Name\n\n> Description...",
      "reason": "Agent discovery entry point"
    },
    {
      "path": "docs/openapi.json",
      "content": "{ \"openapi\": \"3.2.0\", ... }",
      "reason": "Machine-readable API spec"
    }
  ]
}
```

### apply_optimizations

Write files to the codebase.

**Input:**

```json
{
  "plan": { "..." : "OptimizationPlan object" },
  "dry_run": false
}
```

**Output:**

```json
{
  "applied": [
    {
      "file": "llms.txt",
      "action": "created",
      "reason": "Agent discovery entry point"
    },
    {
      "file": "docs/openapi.json",
      "action": "created",
      "reason": "Machine-readable API spec"
    }
  ]
}
```

### generate_report

Create structured optimization report.

**Input:**

```json
{
  "plan": { "..." : "OptimizationPlan object" },
  "applied": [...]
}
```

**Output:**

```json
{
  "product": "/path/to/project",
  "language": "rust",
  "score_before": 0.45,
  "score_after": 0.85,
  "gaps_found": 6,
  "files_created": 4,
  "optimizations": [...],
  "gaps": [...]
}
```

## Annotations

All tools use these MCP annotations:

```json
{
  "readOnlyHint": true,
  "destructiveHint": false,
  "idempotentHint": true,
  "openWorldHint": true
}
```

## Usage pattern

```
Agent receives: "Optimize my codebase for agents"

1. scan_codebase(path) → identify gaps
2. analyze_gaps(scan) → generate plan
3. generate_optimizations(plan) → create files
4. apply_optimizations(plan, dry_run=false) → write files
5. generate_report(plan, applied) → output report
```

## Error handling

```json
{
  "error": {
    "code": "PATH_NOT_FOUND",
    "message": "The specified path does not exist",
    "retryable": false
  }
}
```
