use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::DefaultTerminal;
use ratatui_textarea::TextArea;

#[derive(Default, Debug)]
pub struct App {
    text: String,
}

impl App {
    pub fn new(text: Option<String>) -> Self {
        match text {
            Some(text) => Self { text },
            None => Self {
                text: "".to_string(),
            },
        }
    }

    pub fn run(&mut self) -> color_eyre::Result<()> {
        ratatui::run(|terminal| self.render(terminal))
    }

    pub fn render(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        let mut textarea = TextArea::default();
        loop {
            terminal.draw(|frame| frame.render_widget(&textarea, frame.area()))?;
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue
                }

                match (key.code, key.modifiers) {
                    (KeyCode::Esc, _) => break,
                    (KeyCode::Char('c'), KeyModifiers::CONTROL) => break,

                    _ => {
                        textarea.input(key);
                    }
                }
            }
        }
        Ok(())
    }
}
