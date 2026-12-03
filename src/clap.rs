use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use std::fmt;

#[derive(Parser, Debug)]
#[command(version, about = "A Program to calculate hash")]
pub struct MyArgs {
    /// Choose Hash Algorithm
    #[arg(short='a', long="algorithm", default_value_t = Algo::Sha256, global = true)]
    pub algo: Algo,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Clone, Debug)]
pub enum Commands {
    File { path: String },
    Text { text: String },
}

#[derive(ValueEnum, Clone, Copy, Debug)]
pub enum Algo {
    #[value(alias = "m")]
    Md5,
    #[value(alias = "2")]
    Sha256,
    #[value(alias = "5")]
    Sha512,
    #[value(alias = "1")]
    Sha1,
}

impl fmt::Display for Algo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Algo::Md5 => write!(f, "md5"),
            Algo::Sha256 => write!(f, "sha256"),
            Algo::Sha512 => write!(f, "sha512"),
            Algo::Sha1 => write!(f, "sha1"),
        }
    }
}

pub fn print_help() {
    MyArgs::command().print_help().unwrap();
}
