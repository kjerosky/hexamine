use std::{io, path::Path};

use crossterm::event::{self, KeyCode};
use ratatui::{DefaultTerminal, Frame, layout::{Constraint, Direction, Layout, Rect}, style::{Modifier, Style}, text::Line, widgets::{Block, Paragraph, Row, Table, TableState}};

pub struct App {
    program_file_name: String,
    file_path: String,
    file_name: String,
    is_running: bool,
    selected_row: usize,
    selected_col: usize,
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
            selected_row: 0,
            selected_col: 0,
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
        //todo cleanup and do a real implementation from the file content
        let area = frame.area();
        let clamped_area = Rect::new(area.x, area.y, area.width, area.height.min(35));

        let main_block = Block::bordered()
            .title(Line::from(format!(" {} - {} ", self.program_file_name, self.file_name)).centered());
        let layout = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(2),
                Constraint::Length(47),
                Constraint::Length(2),
                Constraint::Fill(1),
            ])
            .split(main_block.inner(clamped_area));

        // We need this extra inner layout so we can right-align the address table.
        let [_, address_area] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(9),
            ])
            .areas(layout[0]);

        let address_rows = [
            Row::new(["00000000:"]),
            Row::new(["00000010:"]),
            Row::new(["00000020:"]),
        ];
        let address_widths = [Constraint::Length(9)];

        let address_table = Table::new(address_rows, address_widths);

        let hex_rows = [
            Row::new(["00", "01", "02", "03", "04", "05", "06", "07", "08", "09", "0A", "0B", "0C", "0D", "0E", "0F"]),
            Row::new(["10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "1A", "1B", "1C", "1D", "1E", "1F"]),
            Row::new(["20", "21", "22", "23", "24", "25", "26", "27", "28", "29", "2A", "2B", "2C", "2D", "2E", "2F"]),
        ];
        let hex_widths: Vec<Constraint> = (0..16).map(|_| {
            Constraint::Length(2)
        }).collect();

        let hex_table = Table::new(hex_rows, hex_widths)
            .cell_highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        let mut hex_table_state = TableState::default()
            .with_selected_cell((self.selected_row, self.selected_col));

        let ascii_rows = [
            Row::new([".", ".", ".", ".", "A", "B", "C", "D", ".", ".", ".", ".", ".", ".", ".", ".", ]),
            Row::new(["E", "F", "G", ".", ".", ".", ".", ".", ".", "K", "E", "I", "T", "H", ".", ".", ]),
            Row::new([".", ".", ".", ".", ".", ".", ".", ".", ".", ".", ".", "H", "I", "1", "2", "3", ]),
        ];
        let ascii_widths: Vec<Constraint> = (0..16).map(|_|
            Constraint::Length(1)
        ).collect();

        let ascii_table = Table::new(ascii_rows, ascii_widths)
            .column_spacing(0)
            .cell_highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        let mut ascii_table_state = TableState::default()
            .with_selected_cell((self.selected_row, self.selected_col));

        frame.render_widget(main_block, clamped_area);
        frame.render_widget(address_table, address_area);
        frame.render_stateful_widget(hex_table, layout[2], &mut hex_table_state);
        frame.render_stateful_widget(ascii_table, layout[4], &mut ascii_table_state);
    }

    // -----------------------------------------------------------------------

    fn handle_events(&mut self) -> io::Result<()>{
        if let Some(key) = event::read()?.as_key_event() {
            match key.code {
                KeyCode::Esc => self.is_running = false,
                KeyCode::Char('k') => self.selected_row -= 1,
                KeyCode::Char('j') => self.selected_row += 1,
                KeyCode::Char('h') => self.selected_col -= 1,
                KeyCode::Char('l') => self.selected_col += 1,
                _ => {},
            };
        }

        Ok(())
    }
}
