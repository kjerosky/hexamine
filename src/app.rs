use std::{io, path::Path};

use crossterm::event::{self, KeyCode};
use ratatui::{DefaultTerminal, Frame, text::Line, widgets::Block};

pub struct App {
    program_file_name: String,
    file_path: String,
    file_name: String,
    is_running: bool,
}

impl App {
    pub fn start(program_file_name: &str, file_path: &str) -> io::Result<()> {
        let file_name = Path::new(file_path).file_name().unwrap();
        let file_name = file_name.to_str().unwrap();
        let file_name = String::from(file_name);

        let mut app = App {
            program_file_name: String::from(program_file_name),
            file_path: String::from(file_path),
            file_name,
            is_running: true,
        };

        ratatui::run(|terminal| app.run(terminal))
    }

    // -----------------------------------------------------------------------

    fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while self.is_running {
            terminal.draw(|frame| self.render(frame))?;
            self.handle_events()?;
        }

        Ok(())
    }

    // -----------------------------------------------------------------------

    fn render(&mut self, frame: &mut Frame) {
        //todo
        frame.render_widget(
            Block::bordered()
                .title(Line::from(format!(" {} - {} ", self.program_file_name, self.file_name)).centered())
            ,
            frame.area()
        );
    }

    // -----------------------------------------------------------------------

    fn handle_events(&mut self) -> io::Result<()>{
        if let Some(key) = event::read()?.as_key_event() {
            match key.code {
                KeyCode::Esc => self.is_running = false,
                _ => {},
            };
        }

        Ok(())
    }
}
