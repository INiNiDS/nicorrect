pub mod engine;
pub mod tui;

use clap::Parser;
use crate::engine::fix;
use crate::tui::open_tui;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    text: Option<Vec<String>>,
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let args = Args::parse();

    match args.text {
        Some(texts) => {
            for text in texts {
                println!("{}", fix(text)?)
            }
        }
        None => open_tui()?
    }
    Ok(())
}


