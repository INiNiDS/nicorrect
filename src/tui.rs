use crate::engine::fix;
use colorgrad::{Gradient, GradientBuilder, LinearGradient};
use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, BorderType, Padding};
use ratatui::{DefaultTerminal, Frame};
use ratatui_textarea::TextArea;
use std::time::Duration;

const SPEED: f32 = 0.002;

#[derive(Default, Debug, PartialEq)]
pub enum Fixed {
    #[default]
    Empty,
    NotFixed,
    Fixed,
}

#[derive(Default, Debug, PartialEq)]
pub struct App {
    text: String,
    fixed: Fixed,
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
    // Function goes crazy w/ biig high complexity ('bout 35)
    pub fn render(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        let mut textarea = TextArea::new(self.text.lines().map(String::from).collect());
        let mut tick: f32 = 0.0;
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
                    block = block
                        .border_style(Style::new().fg(Color::Green))
                        .title("Fixed")
                }
                Fixed::NotFixed => {
                    block = block
                        .border_style(Style::new().fg(Color::Red))
                        .title("Editing")
                }
                Fixed::Empty => {
                    block = block
                        .border_style(Style::new().fg(Color::Gray))
                        .title("Write some text to fix")
                }
            }

            textarea.set_block(block);

            terminal.draw(|frame: &mut Frame| {
                let area = frame.area();
                frame.render_widget(&textarea, area);
                match self.fixed {
                    Fixed::Empty => {
                        Self::gradient(frame.buffer_mut(), area, "lightcyan", "blue", tick).unwrap(); // Is unwrap here acceptable?
                    }
                    Fixed::Fixed => {
                        Self::gradient(frame.buffer_mut(), area, "lightgreen", "green", tick).unwrap();
                    }
                    _ => {}
                }
            })?;
            if event::poll(Duration::from_millis(30))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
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
            tick += SPEED
        }
        Ok(())
    }

    fn gradient(
        buffer: &mut Buffer,
        area: Rect,
        start_color: &str,
        end_color: &str,
        tick: f32
    ) -> color_eyre::Result<()> {
        if area.width <= 2 || area.height <= 2 {
            return Ok(());
        }

        let max_x = area.right() - 1;
        let max_y = area.bottom() - 1;
        let gb = GradientBuilder::new()
            .html_colors(&[start_color, end_color, start_color])
            .build::<LinearGradient>()?;
        for y in area.top()..=max_y {
            for x in area.left()..=max_x {
                if x > area.left() && x < max_x && y > area.top() && y < max_y {
                    continue;
                }
                let dx = (x - area.left()) as f32;
                let dy = (y - area.top()) as f32;
                let max = ((area.width - 1) + (area.height - 1)) as f32;
                let t = ((dx + dy) / max + tick) % 1.0;
                if let Some(cell) = buffer.cell_mut((x, y)) {
                    let color = gb.at(t).to_rgba8();
                    cell.set_fg(Color::Rgb(color[0], color[1], color[2]));
                }
            }
        }
        Ok(())
    }
}
