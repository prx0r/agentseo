# AgentSEO API

## CLI Endpoints

### scan

Scan a codebase for agent-optimization gaps.

```bash
agentseo scan /path/to/project
```

**Output:** Table or JSON with feature detection results.

### plan

Generate optimization plan.

```bash
agentseo plan /path/to/project
```

**Output:** List of gaps and files to create.

### apply

Apply optimizations.

```bash
agentseo apply /path/to/project
agentseo apply /path/to/project --dry-run
```

**Output:** List of files created or would be created.

### optimize

Full workflow: scan + plan + apply + report.

```bash
agentseo optimize /path/to/project
agentseo optimize /path/to/project --dry-run
```

**Output:** Complete optimization report.

### report

Generate structured JSON report.

```bash
agentseo report /path/to/project
```

**Output:** JSON report with all optimization data.

### serve

Start MCP server.

```bash
agentseo serve --transport stdio
```

**Output:** MCP server running on stdio.

## Error responses

```json
{
  "error": {
    "code": "PATH_NOT_FOUND",
    "message": "The specified path does not exist",
    "retryable": false
  }
}
```

## Output formats

### Table (default)

```
🔍 Codebase Scan: /path/to/project

Language: rust
Files: 12
Score: 45%

✅ Agent-optimized features:
  ✓ README
  ✓ JSON output

❌ Missing features:
  ✗ llms.txt
  ✗ OpenAPI spec
```

### JSON

```json
{
  "path": "/path/to/project",
  "language": "rust",
  "score": 0.45,
  "has_llms_txt": false,
  "has_openapi": false
}
```

### Markdown report

```markdown
# Optimization Report

Score: 45% → 85%
Gaps found: 6
Files created: 4

## Gaps

| ID | Category | Title | Severity |
|----|----------|-------|----------|
| GAP-001 | agent-discovery | Add llms.txt | critical |
```
