use clap::{Parser, Subcommand};
use anyhow::Result;
use serde::Serialize;
use reqwest::Client;
use colored::*;
use std::io::{self, Write};

#[derive(Parser)]
#[command(name = "rentops")]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// RentOps Backend API URL
    #[arg(short, long, env = "RENTOPS_API_URL", default_value = "https://rentops.davidnzube.xyz")]
    api_url: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Trigger a remote scan for a Kora node
    Scan {
        #[arg(short, long)]
        kora_node: String,
        #[arg(short, long, default_value = "devnet")]
        network: String,
    },
    /// Fetch current stats from the backend
    Stats,
    /// Reclaim rent from a specific account
    Reclaim {
        #[arg(short, long)]
        account: String,
        #[arg(short = 'K', long)]
        kora_node: String,
        #[arg(short = 'p', long)]
        private_key: Option<String>,
        #[arg(short, long, default_value = "devnet")]
        network: String,
    },
    /// Manage the account whitelist
    Whitelist {
        #[command(subcommand)]
        action: WhitelistAction,
    },
}

#[derive(Subcommand)]
enum WhitelistAction {
    /// List all whitelisted accounts
    List,
    /// Add an account to the whitelist
    Add {
        account: String,
    },
    /// Remove an account from the whitelist
    Remove {
        account: String,
    },
}

#[derive(Serialize)]
struct ScanRequest {
    #[serde(rename = "koraNodes")]
    kora_nodes: Vec<String>,
    network: String,
}

#[derive(Serialize)]
struct ReclaimRequest {
    account: String,
    #[serde(rename = "koraNode")]
    kora_node: String,
    #[serde(rename = "privateKey")]
    private_key: String,
    network: String,
}

#[derive(Serialize)]
struct WhitelistRequest {
    accounts: Vec<String>,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = Client::new();

    match cli.command {
        Commands::Scan { kora_node, network } => {
            println!("{} Initializing deep scan for: {} on {}...", "[LOG]".blue().bold(), kora_node, network);
            let url = format!("{}/api/scan", cli.api_url);
            let res = client.post(url)
                .json(&ScanRequest { kora_nodes: vec![kora_node], network })
                .send()
                .await;
            
            match res {
                Ok(response) => {
                    let json: serde_json::Value = response.json().await?;
                    if json["success"].as_bool().unwrap_or(false) {
                        println!("{} Scan completed successfully!", "[SUCCESS]".green().bold());
                        if let Some(logs) = json["logs"].as_array() {
                            println!("\n{:<12} | {:<44} | {:<12} | {:<10}", "STATUS", "ACCOUNT", "RENT", "ACTION");
                            println!("{:-<90}", "-");
                            for log in logs {
                                let l_type = log["type"].as_str().unwrap_or("-");
                                let acc = log["account"].as_str().unwrap_or("-");
                                let reason = log["reason"].as_str().unwrap_or("-");
                                let amount = log["amount"].as_str().unwrap_or("0.00");
                                
                                let (status_text, action_text) = match reason {
                                    "RECLAIMABLE" => ("RECLAIMABLE".green().bold(), "READY".green()),
                                    "USER_OWNED" => ("USER_OWNED".blue(), "SPONSORED".white()),
                                    "Already_Closed" => ("CLOSED".white().dimmed(), "NONE".white().dimmed()),
                                    _ => (reason.white(), "INFO".white()),
                                };
                                
                                if l_type == "system" && acc == "SCAN_COMPLETE" {
                                    continue;
                                }

                                println!("{:<21} | {:<44} | {:<12} | {:<10}", status_text, acc, amount, action_text);
                            }
                        }
                    } else {
                        println!("{} Scan failed: {}", "[ERROR]".red().bold(), json["error"]);
                    }
                }
                Err(e) => println!("{} Request failed: {}", "[ERROR]".red().bold(), e),
            }
        }
        Commands::Stats => {
            println!("{} Pulling real-time metrics...", "[LOG]".blue().bold());
            let url = format!("{}/api/stats", cli.api_url);
            let res = client.get(url).send().await;

            match res {
                Ok(response) => {
                    let json: serde_json::Value = response.json().await?;
                    println!("\n{}", "--- OPERATIONAL METRICS ---".bold().underline());
                    println!("{:<20} : {}", "Total Locked", format!("{} SOL", json["totalLocked"]).yellow());
                    println!("{:<20} : {}", "Total Reclaimed", format!("{} SOL", json["totalReclaimed"]).green());
                    println!("{:<20} : {}", "Active Accounts", json["activeAccounts"]);
                    println!("{:<20} : {}", "Idle Rent Value", format!("${}", json["idleRent"]).cyan());
                }
                Err(e) => println!("{} Failed to fetch stats: {}", "[ERROR]".red().bold(), e),
            }
        }
        Commands::Reclaim { account, kora_node, private_key, network } => {
            let private_key = match private_key {
                Some(key) => key,
                None => {
                    print!("{} Enter authority private key: ", "[INPUT]".yellow().bold());
                    io::stdout().flush().unwrap();
                    let mut input = String::new();
                    io::stdin().read_line(&mut input).unwrap();
                    input.trim().to_string()
                }
            };

            println!("{} Transmitting reclaim instruction for {}...", "[LOG]".blue().bold(), account);
            let url = format!("{}/api/reclaim", cli.api_url);
            let res = client.post(url)
                .json(&ReclaimRequest { account, kora_node, private_key, network })
                .send()
                .await;

            match res {
                Ok(response) => {
                    let json: serde_json::Value = response.json().await?;
                    if json["success"].as_bool().unwrap_or(false) {
                        println!("{} Success! Signature: {}", "[SUCCESS]".green().bold(), json["tx"].as_str().unwrap_or("-"));
                    } else {
                        let msg = json["message"].as_str()
                            .or(json["error"].as_str())
                            .unwrap_or("Unknown error");
                        println!("{} Reclaim failed: {}", "[ERROR]".red().bold(), msg);

                        if msg.contains("holds tokens") {
                            println!("{} {}", "[HINT]".yellow(), "You must transfer or burn the tokens in this account before closing it.");
                        } else if msg.contains("Cannot reclaim") {
                            println!("{} {}", "[HINT]".yellow(), "Ensure you are using the private key of the account AUTHORITY, not just the payer.");
                        }
                    }
                }
                Err(e) => println!("{} Reclaim failed: {}", "[ERROR]".red().bold(), e),
            }
        }
        Commands::Whitelist { action } => {
            let url = format!("{}/api/whitelist", cli.api_url);
            match action {
                WhitelistAction::List => {
                    println!("{} Fetching protected accounts...", "[LOG]".blue().bold());
                    let res = client.get(url).send().await;
                    if let Ok(response) = res {
                        let json: serde_json::Value = response.json().await?;
                        if let Some(accounts) = json["accounts"].as_array() {
                            println!("\n{}", "--- PROTECTED WHITELIST ---".bold().underline());
                            for acc in accounts {
                                println!("  • {}", acc.as_str().unwrap_or("-"));
                            }
                        }
                    }
                }
                WhitelistAction::Add { account } => {
                    println!("{} Adding {} to protection...", "[LOG]".blue().bold(), account);
                    let mut accounts = Vec::new();
                    // Get current first
                    if let Ok(response) = client.get(&url).send().await {
                        if let Ok(json) = response.json::<serde_json::Value>().await {
                            if let Some(existing) = json["accounts"].as_array() {
                                for a in existing { if let Some(s) = a.as_str() { accounts.push(s.to_string()); } }
                            }
                        }
                    }
                    if !accounts.contains(&account) {
                        accounts.push(account);
                        let res = client.post(url).json(&WhitelistRequest { accounts }).send().await;
                        if res.is_ok() { println!("{} Account added to whitelist.", "[SUCCESS]".green().bold()); }
                    } else {
                        println!("{} Account already whitelisted.", "[INFO]".yellow().bold());
                    }
                }
                WhitelistAction::Remove { account } => {
                    println!("{} Removing {} from protection...", "[LOG]".blue().bold(), account);
                    let mut accounts = Vec::new();
                    if let Ok(response) = client.get(&url).send().await {
                        if let Ok(json) = response.json::<serde_json::Value>().await {
                            if let Some(existing) = json["accounts"].as_array() {
                                for a in existing { 
                                    if let Some(s) = a.as_str() { 
                                        if s != account { accounts.push(s.to_string()); }
                                    } 
                                }
                            }
                        }
                    }
                    let res = client.post(url).json(&WhitelistRequest { accounts }).send().await;
                    if res.is_ok() { println!("{} Account removed from whitelist.", "[SUCCESS]".green().bold()); }
                }
            }
        }
    }

    Ok(())
}