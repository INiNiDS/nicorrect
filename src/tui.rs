use crossterm::event;

pub fn open_tui() -> color_eyre::Result<()> {
    ratatui::run(|terminal| -> std::io::Result<()> {
        loop {
            terminal.draw(|frame| frame.render_widget("Hello", frame.area()))?;
            if event::read()?.is_key_press() {
                break Ok(());
            }
        }
    })?;
    Ok(())
}