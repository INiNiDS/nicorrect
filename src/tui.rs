use std::arch::x86_64::_mm256_floor_pd;
use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::DefaultTerminal;
use ratatui::style::{Color, Style};
use ratatui::text::Text;
use ratatui::widgets::{Block, BorderType, Padding};
use ratatui_textarea::TextArea;
use crate::engine::fix;

#[derive(Default, Debug, PartialEq)]
pub enum Fixed {
    #[default]
    Empty,
    NotFixed,
    Fixed
}

#[derive(Default, Debug, PartialEq)]
pub struct App {
    text: String,
    fixed: Fixed
}

impl App {
    pub fn new(text: Option<String>, fixed: Fixed) -> Self {
        match text {
            Some(text) => Self { text, fixed },
            None => Self {
                text: "".to_string(),
                fixed,
            },
        }
    }

    pub fn run(&mut self) -> color_eyre::Result<()> {
        ratatui::run(|terminal| self.render(terminal))
    }

    // Fsck High Complexity... Should i disable this extension? TODO
    // For now i made high complexity x2 it's about 30 balls with genese now. Maybe i will make this extension 15 before release
    pub fn render(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        let mut textarea = TextArea::new(self.text.lines().map(String::from).collect());
        loop {
            let is_empty = textarea.lines().iter().all(|line| line.trim().is_empty());
            if is_empty {
                self.fixed = Fixed::Empty
            } else if !is_empty && self.fixed != Fixed::Fixed {
                self.fixed = Fixed::NotFixed
            };
            let mut block = Block::bordered()
                .border_type(BorderType::Rounded)
                .padding(Padding::horizontal(1))
                .title_bottom("ESC to Escape | Ctrl + F to fix");

            match self.fixed {
                Fixed::Fixed => {
                    block = block.border_style(Style::new().fg(Color::Green)).title("Fixed")
                }
                Fixed::NotFixed => {
                    block = block.border_style(Style::new().fg(Color::Red)).title("Editing")
                }
                Fixed::Empty => {
                    block= block.border_style(Style::new().fg(Color::Gray)).title("Write some text to fix")
                }
            }

            textarea.set_block(block);

            terminal.draw(|frame| frame.render_widget(&textarea, frame.area()))?;
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue
                }

                match (key.code, key.modifiers) {
                    (KeyCode::Esc, _) => break,
                    (KeyCode::Char('c'), KeyModifiers::CONTROL) => break,
                    (KeyCode::Char('f'), KeyModifiers::CONTROL) => {
                        if self.fixed != Fixed::Empty {
                            self.fixed = Fixed::Fixed
                        }
                        let mut text = textarea.lines().join("\n");
                        text = fix(&*text)?;
                        textarea = TextArea::new(text.lines().map(String::from).collect());
                    }
                    _ => {
                        if textarea.input(key) {
                            self.fixed = Fixed::NotFixed
                        }
                    }
                }
            }
        }
        Ok(())
    }
}
