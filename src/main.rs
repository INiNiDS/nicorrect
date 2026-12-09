pub mod engine;
pub mod tui;

use crate::tui::Fixed;
use clap::Parser;
use crate::engine::Engine;
use crate::tui::App;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// Write text to analyze
    text: Option<Vec<String>>,
    #[arg(short, long, default_value_t = false)]
    /// Open Tui (opens automatically if text doesn't supply)
    ot: bool
}

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let args = Args::parse();
    let engine = Engine::new();

    match args.text {
        Some(texts) => {
            for text in &texts {
                println!("{}", engine.fix(text)?)
            }
            if args.ot {
                let mut app = App::new(Some(texts.join("\n")), Fixed::NotFixed, engine);
                app.run()?;
            }
        }
        None => {
            let mut app = App::new(None, Fixed::Empty, engine);
            app.run()?;
        }
    }
    Ok(())
}

