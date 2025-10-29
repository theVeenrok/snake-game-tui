use anyhow::Result;
use ratatui::crossterm::{self, event};
use std::{io, time};

pub struct App {
    is_running: bool,
}

impl App {
    pub fn new() -> Self {
        Self { is_running: false }
    }
    
    pub fn run(&mut self) -> Result<()> {
        self.is_running = true;

        // Initialize the terminal.
        crossterm::terminal::enable_raw_mode()?;

        let stdout = io::stdout();
        let backend = ratatui::backend::CrosstermBackend::new(stdout);
        let mut terminal = ratatui::Terminal::new(backend)?;

        crossterm::execute!(
            terminal.backend_mut(),
            crossterm::terminal::EnterAlternateScreen
        )?;

        while self.is_running {
            if event::poll(time::Duration::from_millis(100))? {
                if let event::Event::Key(key_event) = event::read()? {
                    match key_event.code {
                        event::KeyCode::Char('q') => {
                            self.exit();
                        }
                        _ => {}
                    }
                }
            }
        }

        crossterm::terminal::disable_raw_mode()?;

        crossterm::execute!(
            terminal.backend_mut(),
            crossterm::terminal::LeaveAlternateScreen
        )?;

        Ok(())
    }
    
    fn exit(&mut self) {
        self.is_running = false;
    }
}
