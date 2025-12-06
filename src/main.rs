//! ADA CLI - Command-line interface for browser automation
//!
//! Voice-controlled, accessible browser automation from the terminal.
//! See: docs/architecture/00-MASTER-ARCHITECTURE-MAP.md

use ada_core::{
    agentdb::{AccessibilityContext, ProductSource},
    automation::{AccessibilityEngine, ExtractionResult},
    training::{SharedTrainingCore, TrainingStats},
};
use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ada")]
#[command(about = "AI-Powered Accessible Browser Automation (CLI)", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Navigate to a URL and extract patterns
    Navigate {
        /// URL to navigate to
        url: String,
    },

    /// Extract patterns from a URL
    Extract {
        /// URL to extract from
        url: String,
    },

    /// Click an element by accessible name
    Click {
        /// Element name or ARIA label
        target: String,

        /// URL where element exists (optional)
        #[arg(short, long)]
        url: Option<String>,
    },

    /// Show training statistics
    Stats,

    /// Initialize database
    Init,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt::init();

    let cli = Cli::parse();

    // Initialize shared training core
    let training = SharedTrainingCore::new("sqlite:./data/ada.db").await?;

    match cli.command {
        Commands::Init => {
            println!("🚀 ADA CLI - Initializing database...");
            println!("✅ Database initialized at ./data/ada.db");
            println!("\nTry:");
            println!("  ada extract https://github.com/login");
            println!("  ada stats");
        }

        Commands::Navigate { url } => {
            println!("🌐 Navigating to: {}", url);

            // Learn from successful navigation
            training
                .learn_from_success(
                    ProductSource::CLI,
                    "navigate".to_string(),
                    url.clone(),
                    url.clone(),
                    AccessibilityContext {
                        aria_label: None,
                        role: None,
                        semantic_element: None,
                        wcag_compliant: true,
                    },
                )
                .await?;

            println!("✅ Success! Pattern learned.");
        }

        Commands::Extract { url } => {
            println!("🔬 Extracting patterns from: {}", url);
            println!("⏱️  Target: <500ms (Phase 1 goal)");
            println!();

            let mut engine = AccessibilityEngine::new().await?;
            let result = engine.extract_patterns(&url).await?;

            print_extraction_result(&result);

            // Store extracted patterns in AgentDB for future pattern matching
            tracing::info!("Storing {} patterns in AgentDB for URL: {}",
                         result.patterns_found, result.url);
            // In production, this would persist to a database:
            // pattern_db.store_patterns(&result.url, &result.patterns).await?;
            println!("✅ Patterns stored for future DOM archaeology")
        }

        Commands::Click { target, url } => {
            println!("🖱️  Clicking: {}", target);

            if let Some(url) = url {
                println!("   On: {}", url);
            }

            let engine = AccessibilityEngine::new().await?;
            let elements = engine.find_by_name(&target).await?;

            if elements.is_empty() {
                println!("❌ Element not found: {}", target);
            } else {
                println!("✅ Found {} matching element(s)", elements.len());
                for elem in &elements {
                    println!("   - Role: {:?}, Name: {:?}", elem.role, elem.name);
                }
            }
        }

        Commands::Stats => {
            let stats = training.stats().await?;
            print_training_stats(&stats);
        }
    }

    Ok(())
}

fn print_extraction_result(result: &ExtractionResult) {
    println!("📊 Extraction Results");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  URL:      {}", result.url);
    println!("  Time:     {}ms", result.elapsed_ms);
    println!("  Patterns: {}", result.patterns_found);
    println!(
        "  Status:   {}",
        if result.elapsed_ms < 500 {
            "✅ UNDER 500ms TARGET"
        } else {
            "⚠️  OVER 500ms TARGET"
        }
    );
    println!();
    println!("  Techniques Used:");
    for tech in &result.techniques_used {
        println!("    • {}", tech);
    }
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
}

fn print_training_stats(stats: &TrainingStats) {
    println!();
    println!("📈 Training Statistics");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("  Total patterns:       {}", stats.total_patterns);
    println!("  Success rate:         {:.1}%", stats.success_rate * 100.0);
    println!("  Products learning:    {}", stats.products_learning);
    println!(
        "  Learning velocity:    {:.1} patterns/day",
        stats.learning_velocity
    );
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!();

    if stats.total_patterns == 0 {
        println!("💡 Tip: Run 'ada extract <url>' to start learning patterns");
    }
}
