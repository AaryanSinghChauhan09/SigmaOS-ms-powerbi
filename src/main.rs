#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "sigmaos-ms-powerbi", about = "MS PowerBI semantic model and report bridge for SigmaOS")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("sigmaos-ms-powerbi: no entries configured."),
        Commands::Status => println!("sigmaos-ms-powerbi: ready."),
    }
}
