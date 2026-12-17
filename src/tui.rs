use std::sync::Arc;
use crate::engine::Engine;
use colorgrad::{Gradient, GradientBuilder, LinearGradient};
use crossterm::event;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Color, Style};
use ratatui::widgets::{Block, BorderType, Padding};
use ratatui::{DefaultTerminal, Frame};
use ratatui_textarea::TextArea;
use std::time::Duration;
use tokio::sync::oneshot::error::TryRecvError;
use tokio::sync::oneshot::Receiver;

const SPEED: f32 = 0.002;

struct Gradients {
    empty: LinearGradient,
    fixed: LinearGradient
}

#[derive(Default, Debug, PartialEq)]
pub enum PollResult {
    Break,
    Continue,
    #[default]
    Nothing
}

#[derive(Default, Debug, PartialEq)]
pub enum Fixed {
    #[default]
    Empty,
    NotFixed,
    Fixed,
}

pub struct App {
    text: String,
    fixed: Fixed,
    engine: Arc<Engine>,
    pending: Option<Receiver<color_eyre::Result<String>>>
}

impl App {
    pub fn new(text: Option<String>, fixed: Fixed, engine: Arc<Engine>) -> Self {
        Self {
            text: text.unwrap_or_default(),
            fixed,
            engine,
            pending: None,
        }
    }

    pub fn run(&mut self) -> color_eyre::Result<()> {
        ratatui::run(|terminal| self.render(terminal))
    }

    pub fn render(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<()> {
        let mut textarea = TextArea::new(self.text.lines().map(String::from).collect());
        let mut tick: f32 = 0.0;
        let gb_et = GradientBuilder::new()
            .html_colors(&["lightcyan", "blue", "lightcyan"])
            .build::<LinearGradient>()?;
        let gb_fx = GradientBuilder::new()
            .html_colors(&["lightgreen", "green", "lightgreen"])
            .build::<LinearGradient>()?;
        let gradients = Gradients {empty: gb_et, fixed: gb_fx};
        loop {
            if let Some(rx) = &mut self.pending {
                match rx.try_recv() {
                    Ok(res) => {
                        self.pending = None;
                        let fixed = res?;
                        textarea = TextArea::new(fixed.lines().map(String::from).collect());
                        if self.fixed != Fixed::Empty {
                            self.fixed = Fixed::Fixed
                        }
                    }
                    Err(TryRecvError::Empty) => {}
                    Err(TryRecvError::Closed) => {
                        self.pending = None
                    }
                }
            }
            self.change_fixed_status(&textarea);
            let block = self.create_block();
            textarea.set_block(block);

            self.draw(&textarea, terminal, tick, &gradients)?;
            match self.watch_event(&mut textarea)? {
                PollResult::Break => {break}
                PollResult::Continue => {continue}
                PollResult::Nothing => {}
            }

            tick = (tick + SPEED) % 1.0
        }
        Ok(())
    }

    fn change_fixed_status(&mut self, text_area: &TextArea) {
        let is_empty = text_area.lines().iter().all(|line| line.trim().is_empty());
        if is_empty {
            self.fixed = Fixed::Empty
        } else if !is_empty && self.fixed != Fixed::Fixed {
            self.fixed = Fixed::NotFixed
        };
    }

    fn create_block(&self) -> Block<'static> {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .padding(Padding::horizontal(1))
            .title_bottom("ESC to Escape | Ctrl + F to fix");

        match self.fixed {
            Fixed::Fixed => {
                block
                    .border_style(Style::new().fg(Color::Green))
                    .title("Fixed")
            }
            Fixed::NotFixed => {
                block
                    .border_style(Style::new().fg(Color::Red))
                    .title("Editing")
            }
            Fixed::Empty => {
                block
                    .border_style(Style::new().fg(Color::Gray))
                    .title("Write some text to fix")
            }
        }
    }

    fn draw(&self, textarea: &TextArea, terminal: &mut DefaultTerminal, tick: f32, gradients: &Gradients) -> color_eyre::Result<()> {
        terminal.draw(|frame: &mut Frame| {
            let area = frame.area();
            frame.render_widget(textarea, area);
            match self.fixed {
                Fixed::Empty => {
                    Self::gradient(frame.buffer_mut(), area, &gradients.empty, tick);
                }
                Fixed::Fixed => {
                    Self::gradient(frame.buffer_mut(), area, &gradients.fixed, tick);
                }
                _ => {}
            }
        })?;
        Ok(())
    }

    fn watch_event(&mut self, textarea: &mut TextArea) -> color_eyre::Result<PollResult> {
        if event::poll(Duration::from_millis(30))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    return Ok(PollResult::Continue);
                }

                return self.match_keys(key, textarea)
            }
        }
        Ok(PollResult::Nothing)
    }

    fn gradient(
        buffer: &mut Buffer,
        area: Rect,
        gb: &LinearGradient,
        tick: f32
    ) {
        if area.width <= 2 || area.height <= 2 {
            return;
        }

        let max_x = area.right() - 1;
        let max_y = area.bottom() - 1;
        let max = ((area.width - 1) + (area.height - 1)) as f32;

        for y in area.top()..=max_y {
            for x in area.left()..=max_x {
                if x > area.left() && x < max_x && y > area.top() && y < max_y {
                    continue;
                }
                let dx = (x - area.left()) as f32;
                let dy = (y - area.top()) as f32;
                let t = ((dx + dy) / max + tick) % 1.0;
                if let Some(cell) = buffer.cell_mut((x, y)) {
                    let color = gb.at(t).to_rgba8();
                    cell.set_fg(Color::Rgb(color[0], color[1], color[2]));
                }
            }
        }
    }

    fn match_keys(&mut self, key: KeyEvent, textarea: &mut TextArea) -> color_eyre::Result<PollResult> {
        match (key.code, key.modifiers) {
            (KeyCode::Esc, _) => Ok(PollResult::Break),
            (KeyCode::Char('c'), KeyModifiers::CONTROL) => Ok(PollResult::Break),
            (KeyCode::Char('f'), KeyModifiers::CONTROL) => {
                if self.fixed != Fixed::Empty {
                    self.fixed = Fixed::Fixed
                }
                let text = textarea.lines().join("\n");
                let engine = Arc::clone(&self.engine);
                let (tx, rx) = tokio::sync::oneshot::channel();
                tokio::spawn(async move {
                    let _ = tx.send(engine.fix(&text).await);
                });
                self.pending= Some(rx);
                Ok(PollResult::Nothing)
            }
            _ => {
                if textarea.input(key) {
                    self.fixed = Fixed::NotFixed
                }
                Ok(PollResult::Nothing)
            }
        }
    }
}
