mod checks;
mod scanner;

use anyhow::Result;
use checks::{all_checks, CheckCategory};
use clap::{Parser, Subcommand};
use scanner::Scanner;
use serde::{Deserialize, Serialize};

#[derive(Parser)]
#[command(name = "agentseo")]
#[command(about = "Agent-native web performance checker")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan a URL against all agent-native checks
    Scan {
        /// URL to scan
        url: String,

        /// Output format
        #[arg(short, long, default_value = "table")]
        format: OutputFormat,

        /// Only run checks in a specific category
        #[arg(short, long)]
        category: Option<String>,
    },

    /// List all available checks
    Checks {
        /// Filter by category
        #[arg(short, long)]
        category: Option<String>,
    },

    /// Run MCP server
    Serve {
        /// Transport type
        #[arg(short, long, default_value = "stdio")]
        transport: String,
    },
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum OutputFormat {
    Table,
    Json,
    Markdown,
}

#[derive(Serialize, Deserialize)]
struct ScanReport {
    url: String,
    scanned_at: String,
    total_checks: usize,
    passed: usize,
    failed: usize,
    warnings: usize,
    skipped: usize,
    score: f64,
    results: Vec<checks::CheckResult>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scan { url, format, category } => {
            let scanner = Scanner::new();
            let results = scanner.scan(&url).await?;

            let filtered = if let Some(ref cat) = category {
                let cat_enum = match cat.as_str() {
                    "html" => Some(CheckCategory::Html),
                    "javascript" | "js" => Some(CheckCategory::JavaScript),
                    "assets" => Some(CheckCategory::Assets),
                    "caching" | "cache" => Some(CheckCategory::Caching),
                    "api" => Some(CheckCategory::Api),
                    "mcp" => Some(CheckCategory::Mcp),
                    "seo" => Some(CheckCategory::Seo),
                    "agent" => Some(CheckCategory::Agent),
                    "performance" | "perf" => Some(CheckCategory::Performance),
                    "security" => Some(CheckCategory::Security),
                    _ => None,
                };
                if let Some(c) = cat_enum {
                    let check_ids: Vec<String> = checks::checks_by_category(&c).into_iter().map(|c| c.id).collect();
                    results.into_iter().filter(|r| check_ids.contains(&r.check_id)).collect()
                } else {
                    results
                }
            } else {
                results
            };

            let passed = filtered.iter().filter(|r| r.status == checks::CheckStatus::Pass).count();
            let failed = filtered.iter().filter(|r| r.status == checks::CheckStatus::Fail).count();
            let warnings = filtered.iter().filter(|r| r.status == checks::CheckStatus::Warn).count();
            let skipped = filtered.iter().filter(|r| r.status == checks::CheckStatus::Skip).count();
            let total = filtered.len();
            let score = if total > 0 { passed as f64 / total as f64 } else { 0.0 };

            let report = ScanReport {
                url: url.clone(),
                scanned_at: chrono::Utc::now().to_rfc3339(),
                total_checks: total,
                passed,
                failed,
                warnings,
                skipped,
                score,
                results: filtered,
            };

            match format {
                OutputFormat::Json => {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                }
                OutputFormat::Markdown => {
                    println!("# Agent SEO Report: {}\n", url);
                    println!("**Score: {:.0}%** ({}/{} passed)\n", score * 100.0, passed, total);
                    println!("| Status | Check | Message |");
                    println!("|--------|-------|---------|");
                    for r in &report.results {
                        let icon = match r.status {
                            checks::CheckStatus::Pass => "✅",
                            checks::CheckStatus::Fail => "❌",
                            checks::CheckStatus::Warn => "⚠️",
                            checks::CheckStatus::Skip => "⏭️",
                            checks::CheckStatus::Error => "🔥",
                        };
                        println!("| {} | {} | {} |", icon, r.check_id, r.message);
                    }
                }
                OutputFormat::Table => {
                    println!("\n🔍 Agent SEO Scan: {}\n", url);
                    println!("Score: {:.0}% ({}/{} passed)\n", score * 100.0, passed, total);

                    for r in &report.results {
                        let icon = match r.status {
                            checks::CheckStatus::Pass => "✅",
                            checks::CheckStatus::Fail => "❌",
                            checks::CheckStatus::Warn => "⚠️",
                            checks::CheckStatus::Skip => "⏭️",
                            checks::CheckStatus::Error => "🔥",
                        };
                        println!("{} {:30} {}", icon, r.check_id, r.message);
                    }

                    println!("\n---");
                    println!("✅ Passed: {} | ❌ Failed: {} | ⚠️ Warnings: {} | ⏭️ Skipped: {}", passed, failed, warnings, skipped);
                }
            }
        }

        Commands::Checks { category } => {
            let checks = if let Some(ref cat) = category {
                let cat_enum = match cat.as_str() {
                    "html" => Some(CheckCategory::Html),
                    "javascript" | "js" => Some(CheckCategory::JavaScript),
                    "assets" => Some(CheckCategory::Assets),
                    "caching" | "cache" => Some(CheckCategory::Caching),
                    "api" => Some(CheckCategory::Api),
                    "mcp" => Some(CheckCategory::Mcp),
                    "seo" => Some(CheckCategory::Seo),
                    "agent" => Some(CheckCategory::Agent),
                    "performance" | "perf" => Some(CheckCategory::Performance),
                    "security" => Some(CheckCategory::Security),
                    _ => None,
                };
                if let Some(c) = cat_enum {
                    checks::checks_by_category(&c)
                } else {
                    all_checks()
                }
            } else {
                all_checks()
            };

            println!("\n📋 Available Checks ({} total)\n", checks.len());
            for c in &checks {
                let severity = match c.severity {
                    checks::Severity::Critical => "🔴",
                    checks::Severity::High => "🟠",
                    checks::Severity::Medium => "🟡",
                    checks::Severity::Low => "🟢",
                    checks::Severity::Info => "⚪",
                };
                println!("{} {:35} {}", severity, c.id, c.name);
            }
        }

        Commands::Serve { transport } => {
            println!("🚀 Starting AgentSEO MCP server (transport: {})", transport);
            println!("   Tools: scan_url, list_checks, get_check_details");
            // MCP server would be implemented here
            // For now, just a placeholder
        }
    }

    Ok(())
}
