use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    #[command(subcommand)]
    pub commands: TodoCommands,
}


#[derive(Debug, Subcommand)]
pub enum TodoCommands {
    Repl,
    Add {
        #[arg(short, long)]
        name: String,
    },
    List,
    Done {
        #[arg(short, long)]
        id: String,
    }
}
