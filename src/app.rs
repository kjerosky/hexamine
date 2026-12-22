use std::{io, path::Path};

use crossterm::event::{self, KeyCode, KeyModifiers};
use ratatui::{DefaultTerminal, Frame, layout::{Constraint, Direction, Layout, Rect}, style::{Color, Modifier, Style, Styled, Stylize}, text::Line, widgets::{Block, Clear, Paragraph, Row, Table, TableState}};

use crate::file_accessor::FileAccessor;

#[derive(PartialEq)]
enum AppState {
    View,
    InputGoToAddress,
}

pub struct App {
    program_file_name: String,
    file_name: String,
    is_running: bool,
    focused_address: usize,
    file_accessor: FileAccessor,
    state: AppState,
    address_input: String,
}

impl App {
    pub fn start(program_file_name: &str, file_path: &str) -> io::Result<()> {
        let file_name = Path::new(file_path).file_name().unwrap();
        let file_name = file_name.to_str().unwrap();
        let file_name = String::from(file_name);

        let mut app = App {
            program_file_name: String::from(program_file_name),
            file_name,
            is_running: true,
            focused_address: 0,
            file_accessor: FileAccessor::open(file_path),
            state: AppState::View,
            address_input: String::new(),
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
        let clamped_area = Rect::new(area.x, area.y, area.width, area.height.min(256));

        let main_block = Block::bordered()
            .title_bottom(Line::from(format!(" <h/j/k/l> left/down/up/right | <g> top | <G> bottom | <Ctrl+g> go to | <q/Esc> quit ")).centered())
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

        let table_rows = layout[2].height as usize;
        let center_table_row = table_rows / 2;
        let base_row_address_for_focused_address = self.focused_address & (!0b1111);
        let focused_address_row = base_row_address_for_focused_address / 16;
        let max_base_row_address_for_file = (self.file_accessor.size() - 1) & (!0b1111);
        let max_row_for_file = max_base_row_address_for_file / 16;
        let do_file_contents_fit_on_screen = max_row_for_file + 1 <= table_rows;

        //todo recheck this logic to see if it needs cleaned up and/or simplified
        let starting_address = if do_file_contents_fit_on_screen || focused_address_row < center_table_row {
            0
        } else if max_row_for_file - center_table_row < focused_address_row {
            (max_row_for_file - table_rows + 1) * 16
        } else {
            (focused_address_row - center_table_row) * 16
        };
        let table_contents = self.get_table_contents(starting_address, table_rows);

        let relative_focused_address = self.focused_address - starting_address;
        let focused_row = relative_focused_address / 16;
        let focused_column = relative_focused_address % 16;

        // We need this extra inner layout so we can right-align the address table.
        let [_, address_area] = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Fill(1),
                Constraint::Length(9),
            ])
            .areas(layout[0]);

        let address_rows_count = table_rows.min(max_row_for_file + 1);
        let address_rows = self.generate_address_rows(starting_address, address_rows_count);
        let address_widths = [Constraint::Length(9)];

        let address_table = Table::new(address_rows, address_widths);

        let hex_rows = self.convert_table_contents_to_hex_rows(&table_contents);
        let hex_widths: Vec<Constraint> = (0..16).map(|_| {
            Constraint::Length(2)
        }).collect();

        let hex_table = Table::new(hex_rows, hex_widths)
            .cell_highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        let mut hex_table_state = TableState::default()
            .with_selected_cell((focused_row, focused_column));

        let ascii_rows = self.convert_table_contents_to_ascii_rows(&table_contents);
        let ascii_widths: Vec<Constraint> = (0..16).map(|_|
            Constraint::Length(1)
        ).collect();

        let ascii_table = Table::new(ascii_rows, ascii_widths)
            .column_spacing(0)
            .cell_highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        let mut ascii_table_state = TableState::default()
            .with_selected_cell((focused_row, focused_column));

        frame.render_widget(main_block, clamped_area);
        frame.render_widget(address_table, address_area);
        frame.render_stateful_widget(hex_table, layout[2], &mut hex_table_state);
        frame.render_stateful_widget(ascii_table, layout[4], &mut ascii_table_state);

        if self.state == AppState::InputGoToAddress {
            let submit_control_text_style = Style::default().fg(
                if self.address_input.len() > 0 { Color::White } else { Color::DarkGray }
            );

            let address_input_style = Style::default().fg(Color::Green);
            let address_input_block = Block::bordered()
                .border_style(address_input_style)
                .title_style(address_input_style)
                .title(Line::from(" Go to hex address... ").centered())
                .title_bottom(Line::from(vec![
                    " <Esc> Cancel | ".white(),
                    "<Enter> Submit ".set_style(submit_control_text_style),
                ]).centered());
            let address_input_area = clamped_area.centered(Constraint::Length(40), Constraint::Length(3));
            frame.render_widget(Clear, address_input_area);

            let input_text = format!("0x{}_", self.address_input);
            let input_text_content = Paragraph::new(input_text).block(address_input_block);
            frame.render_widget(input_text_content, address_input_area);
        }
    }

    // -----------------------------------------------------------------------

    fn handle_events(&mut self) -> io::Result<()>{
        if let Some(key) = event::read()?.as_key_event() {
            match self.state {
                AppState::View => {
                    match key.code {
                        KeyCode::Esc | KeyCode::Char('q') => self.is_running = false,
                        KeyCode::Char('k') => self.change_focused_address(-16),
                        KeyCode::Char('j') => self.change_focused_address(16),
                        KeyCode::Char('h') => self.change_focused_address(-1),
                        KeyCode::Char('l') => self.change_focused_address(1),
                        KeyCode::Char('G') => self.focused_address = self.file_accessor.size() - 1,
                        KeyCode::Char('g') => {
                            if key.modifiers.contains(KeyModifiers::CONTROL) {
                                self.address_input.clear();
                                self.state = AppState::InputGoToAddress;
                            } else {
                                self.focused_address = 0;
                            }
                        },
                        _ => {},
                    };
                },
                AppState::InputGoToAddress => {
                    match key.code {
                        KeyCode::Esc => self.state = AppState::View,
                        KeyCode::Backspace => _ = self.address_input.pop(),
                        KeyCode::Enter => {
                            if self.address_input.len() > 0 {
                                // Input only allows characters of the regex [0-9a-fA-F], so we can unwrap without issue here.
                                let target_address = usize::from_str_radix(&self.address_input, 16).unwrap();
                                self.focused_address = target_address.clamp(0, self.file_accessor.size() - 1);

                                self.state = AppState::View;
                            }
                        },
                        key_code => self.append_to_address_input(key_code),
                    };
                },
            };
        }

        Ok(())
    }

    // -----------------------------------------------------------------------

    fn append_to_address_input(&mut self, key_code: KeyCode) {
        if self.address_input.len() >= 8 {
            return;
        }

        match key_code {
            KeyCode::Char('0') => self.address_input.push('0'),
            KeyCode::Char('1') => self.address_input.push('1'),
            KeyCode::Char('2') => self.address_input.push('2'),
            KeyCode::Char('3') => self.address_input.push('3'),
            KeyCode::Char('4') => self.address_input.push('4'),
            KeyCode::Char('5') => self.address_input.push('5'),
            KeyCode::Char('6') => self.address_input.push('6'),
            KeyCode::Char('7') => self.address_input.push('7'),
            KeyCode::Char('8') => self.address_input.push('8'),
            KeyCode::Char('9') => self.address_input.push('9'),
            KeyCode::Char('a') | KeyCode::Char('A') => self.address_input.push('A'),
            KeyCode::Char('b') | KeyCode::Char('B') => self.address_input.push('B'),
            KeyCode::Char('c') | KeyCode::Char('C') => self.address_input.push('C'),
            KeyCode::Char('d') | KeyCode::Char('D') => self.address_input.push('D'),
            KeyCode::Char('e') | KeyCode::Char('E') => self.address_input.push('E'),
            KeyCode::Char('f') | KeyCode::Char('F') => self.address_input.push('F'),
            _ => {},
        };
    }

    // -----------------------------------------------------------------------

    fn change_focused_address(&mut self, delta: isize) {
        self.focused_address = self.focused_address.saturating_add_signed(delta);
        if self.focused_address >= self.file_accessor.size() {
            self.focused_address = self.file_accessor.size() - 1;
        }
    }

    // -----------------------------------------------------------------------

    fn generate_address_rows(&self, starting_address: usize, row_count: usize) -> Vec<Row<'_>> {
        (0..row_count).map(|i|
            Row::new(vec![format!("{:08X}:", starting_address + 16 * i)]))
        .collect()
    }

    // -----------------------------------------------------------------------

    fn get_table_contents(&mut self, starting_address: usize, table_rows: usize) -> Vec<u8> {
        let ending_address = self.file_accessor.size().min(starting_address + 16 * table_rows);

        Vec::from(
            self.file_accessor.get_contents(starting_address..ending_address)
        )
    }

    // -----------------------------------------------------------------------

    fn convert_table_contents_to_hex_rows(&self, table_contents: &Vec<u8>) -> Vec<Row<'_>> {
        let mut hex_rows: Vec<Row> = Vec::new();
        for row_start_index in (0..table_contents.len()).step_by(16) {
            let row_end_index = table_contents.len().min(row_start_index + 16);
            hex_rows.push(
                Row::new(
                    table_contents[row_start_index..row_end_index].iter()
                        .map(|byte| format!("{:02X}", byte))
                        .collect::<Vec<String>>()
                )
            );
        }

        hex_rows
    }

    // -----------------------------------------------------------------------

    fn convert_table_contents_to_ascii_rows(&self, table_contents: &Vec<u8>) -> Vec<Row<'_>> {
        let mut ascii_rows: Vec<Row> = Vec::new();
        for row_start_index in (0..table_contents.len()).step_by(16) {
            let row_end_index = table_contents.len().min(row_start_index + 16);
            ascii_rows.push(
                Row::new(
                    table_contents[row_start_index..row_end_index].iter()
                        .map(|byte|
                            if (32..127).contains(byte) {
                                (*byte as char).to_string()
                            } else {
                                String::from(".")
                            }
                        )
                        .collect::<Vec<String>>()
                )
            );
        }

        ascii_rows
    }
}
