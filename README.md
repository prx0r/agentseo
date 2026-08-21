# AgentSEO

> MCP server that inspects codebases and makes them agent-optimized. Scans any project, identifies missing agent-friendly files, and generates them automatically.

## What it does

AgentSEO scans a codebase and checks for 12 agent-optimization features:

| Feature | File/Pattern | Why it matters |
|---------|--------------|----------------|
| llms.txt | `llms.txt` | Agent discovery entry point |
| OpenAPI | `docs/openapi.json` | Machine-readable API spec |
| MCP docs | `docs/mcp.md` | Tool definitions for agents |
| API docs | `docs/api.md` | Endpoint specs for agents |
| Structured errors | `retryable`, `retry_after` in code | Agents auto-retry without reasoning |
| Provenance | `verified_at`, `schema_version` in code | Agents verify data freshness |
| Batch ops | `batch`, `bulk` in code | One call handles multiple items |
| robots.txt | `static/robots.txt` | Crawler access for agents |
| sitemap.xml | `static/sitemap.xml` | Crawler discovery |
| JSON output | `json`, `serde_json` in code | Machine-readable output |
| MCP server | `mcp.rs`, `mcp.ts` in code | Direct agent tool access |
| CLI | `cli`, `main`, `bin` in filenames | Command-line interface |

## How it works

```
1. scan_codebase(path)
   ↓
   Walks directory tree
   Detects language (Rust/TS/Python/Go)
   Checks for each feature
   Returns CodebaseScan with score
   ↓
2. analyze_gaps(scan)
   ↓
   Identifies missing features
   Returns list of OptimizationGap
   ↓
3. generate_plan(scan)
   ↓
   Creates files to generate
   Returns OptimizationPlan
   ↓
4. apply_plan(plan, dry_run)
   ↓
   Creates missing files
   Returns AppliedOptimization[]
   ↓
5. generate_report(plan, applied)
   ↓
   Returns JSON report
```

## Quick start

```bash
# Build
cargo build --release

# Scan a project
./target/release/agentseo scan /path/to/project

# Generate plan
./target/release/agentseo plan /path/to/project

# Apply optimizations
./target/release/agentseo apply /path/to/project

# Full workflow
./target/release/agentseo optimize /path/to/project

# Dry run (no files created)
./target/release/agentseo optimize /path/to/project --dry-run
```

## MCP Server

Start the MCP server for agent integration:

```bash
./target/release/agentseo serve --transport stdio
```

### Tools

#### scan_codebase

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
  "has_openapi": false,
  "score": 0.45,
  "files": ["src/main.rs", "Cargo.toml", ...]
}
```

#### analyze_gaps

Analyze gaps and generate optimization plan.

**Input:**

```json
{
  "scan": { ... }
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
      "severity": "critical",
      "file_to_create": "llms.txt"
    }
  ]
}
```

#### generate_optimizations

Create missing agent-optimized files.

**Input:**

```json
{
  "plan": { ... }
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
    }
  ]
}
```

#### apply_optimizations

Write files to the codebase.

**Input:**

```json
{
  "plan": { ... },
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
    }
  ]
}
```

#### generate_report

Create structured optimization report.

**Input:**

```json
{
  "plan": { ... },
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
  "optimizations": [...]
}
```

## Score calculation

Each feature contributes to the score:

| Feature | Score |
|---------|-------|
| llms.txt | +15% |
| OpenAPI | +15% |
| MCP docs | +10% |
| API docs | +10% |
| Structured errors | +10% |
| Provenance | +10% |
| MCP server | +10% |
| README | +10% |
| Batch ops | +5% |
| JSON output | +5% |
| robots.txt | +5% |
| sitemap.xml | +5% |

## Example output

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
  ✗ MCP documentation
  ✗ API documentation
  ✗ Structured errors
  ✗ Provenance metadata
  ✗ Batch operations
  ✗ robots.txt
  ✗ sitemap.xml
```

## Links

- [GitHub](https://github.com/prx0r/agentseo)
- [MCP Documentation](/docs/mcp.md)
- [API Documentation](/docs/api.md)
