mod optimizer;
mod scanner;

use anyhow::Result;
use clap::{Parser, Subcommand};
use optimizer::{apply_plan, generate_plan, generate_report};
use scanner::scan_codebase;
use serde::{Deserialize, Serialize};

#[derive(Parser)]
#[command(name = "agentseo")]
#[command(about = "MCP server that inspects codebases and makes them agent-optimized")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Scan a codebase for agent-optimization gaps
    Scan {
        /// Path to codebase
        path: String,
    },

    /// Analyze gaps and generate optimization plan
    Plan {
        /// Path to codebase
        path: String,
    },

    /// Apply optimizations (creates missing files)
    Apply {
        /// Path to codebase
        path: String,

        /// Dry run (show what would be created)
        #[arg(short, long)]
        dry_run: bool,
    },

    /// Full workflow: scan + plan + apply + report
    Optimize {
        /// Path to codebase
        path: String,

        /// Dry run
        #[arg(short, long)]
        dry_run: bool,
    },

    /// Generate optimization report as structured data
    Report {
        /// Path to codebase
        path: String,
    },

    /// Run MCP server
    Serve {
        /// Transport type
        #[arg(short, long, default_value = "stdio")]
        transport: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Scan { path } => {
            let scan = scan_codebase(&path)?;
            println!("\n🔍 Codebase Scan: {}\n", path);
            println!("Language: {}", scan.language.as_deref().unwrap_or("unknown"));
            println!("Files: {}", scan.files.len());
            println!("Score: {:.0}%\n", scan.score * 100.0);

            println!("✅ Agent-optimized features:");
            if scan.has_llms_txt { println!("  ✓ llms.txt"); }
            if scan.has_openapi { println!("  ✓ OpenAPI spec"); }
            if scan.has_mcp_docs { println!("  ✓ MCP documentation"); }
            if scan.has_api_docs { println!("  ✓ API documentation"); }
            if scan.has_structured_errors { println!("  ✓ Structured errors"); }
            if scan.has_provenance { println!("  ✓ Provenance metadata"); }
            if scan.has_batch_ops { println!("  ✓ Batch operations"); }
            if scan.has_json_output { println!("  ✓ JSON output"); }
            if scan.has_mcp_server { println!("  ✓ MCP server"); }

            println!("\n❌ Missing features:");
            if !scan.has_llms_txt { println!("  ✗ llms.txt"); }
            if !scan.has_openapi { println!("  ✗ OpenAPI spec"); }
            if !scan.has_mcp_docs { println!("  ✗ MCP documentation"); }
            if !scan.has_api_docs { println!("  ✗ API documentation"); }
            if !scan.has_structured_errors { println!("  ✗ Structured errors"); }
            if !scan.has_provenance { println!("  ✗ Provenance metadata"); }
            if !scan.has_batch_ops { println!("  ✗ Batch operations"); }
            if !scan.has_robots_txt { println!("  ✗ robots.txt"); }
            if !scan.has_sitemap { println!("  ✗ sitemap.xml"); }
        }

        Commands::Plan { path } => {
            let scan = scan_codebase(&path)?;
            let plan = generate_plan(&scan);

            println!("\n📋 Optimization Plan: {}\n", path);
            println!("Score: {:.0}% → {:.0}%\n", plan.score_before * 100.0, plan.score_after * 100.0);
            println!("Gaps found: {}\n", plan.gaps.len());

            for gap in &plan.gaps {
                let severity = match gap.severity.as_str() {
                    "critical" => "🔴",
                    "high" => "🟠",
                    "medium" => "🟡",
                    _ => "🟢",
                };
                println!("{} {} - {}", severity, gap.id, gap.title);
                println!("   {}", gap.description);
                if let Some(ref file) = gap.file_to_create {
                    println!("   → Create: {}", file);
                }
                println!();
            }
        }

        Commands::Apply { path, dry_run } => {
            let scan = scan_codebase(&path)?;
            let plan = generate_plan(&scan);
            let applied = apply_plan(&plan, dry_run)?;

            println!("\n🚀 {} Optimizations\n", if dry_run { "Dry Run" } else { "Applied" });

            for opt in &applied {
                let icon = if dry_run { "📝" } else { "✅" };
                println!("{} {} - {}", icon, opt.file, opt.reason);
            }

            if !dry_run {
                println!("\nScore: {:.0}% → {:.0}%", plan.score_before * 100.0, plan.score_after * 100.0);
            }
        }

        Commands::Optimize { path, dry_run } => {
            println!("🔍 Scanning codebase...");
            let scan = scan_codebase(&path)?;

            println!("📋 Generating plan...");
            let plan = generate_plan(&scan);

            println!("🚀 Applying optimizations...");
            let applied = apply_plan(&plan, dry_run)?;

            println!("📊 Generating report...");
            let report = generate_report(&plan, &applied);

            println!("\n✅ Optimization Complete\n");
            println!("Score: {:.0}% → {:.0}%", plan.score_before * 100.0, plan.score_after * 100.0);
            println!("Files created: {}", applied.len());
            println!("\nReport saved to: {}/OPTIMIZATION_REPORT.json", path);

            if !dry_run {
                std::fs::write(format!("{}/OPTIMIZATION_REPORT.json", path), &report)?;
            }

            println!("\n{}", report);
        }

        Commands::Report { path } => {
            let scan = scan_codebase(&path)?;
            let plan = generate_plan(&scan);
            let applied = apply_plan(&plan, true)?;
            let report = generate_report(&plan, &applied);
            println!("{}", report);
        }

        Commands::Serve { transport } => {
            println!("🚀 Starting AgentSEO MCP server (transport: {})", transport);
            println!("\n📦 Tools:");
            println!("   scan_codebase     - Scan a codebase for agent-optimization gaps");
            println!("   analyze_gaps      - Analyze gaps and generate optimization plan");
            println!("   generate_optimizations - Create missing agent-optimized files");
            println!("   apply_optimizations    - Write files to the codebase");
            println!("   generate_report        - Create structured optimization report");
            println!("\n📋 Usage:");
            println!("   1. scan_codebase(path) → get gaps");
            println!("   2. analyze_gaps(scan) → plan");
            println!("   3. generate_optimizations(plan) → files");
            println!("   4. apply_optimizations(plan) → written");
            println!("   5. generate_report(plan) → JSON report");
        }
    }

    Ok(())
}
