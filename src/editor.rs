use crossterm::event::{read, Event, Event::Key, KeyCode::Char, KeyEvent, KeyModifiers};
use std::io::{stdout, Write, Error};
mod terminal;
use terminal::Terminal;

use crate::editor::terminal::Position;

pub struct Editor {
    should_quit: bool,
}

impl Editor {
    pub fn default() -> Self {
        Editor{ should_quit : false }
    }

    pub fn run(&mut self) {
        Terminal::intialize().unwrap();
        Self::welcome_print().unwrap();
        let result = self.repl();
        Terminal::terminate().unwrap();
        result.unwrap();
    }

    fn repl(&mut self) -> Result<(), Error> {
        loop {
            let event = read()?;
            self.evaluvate_event(&event);
            self.refresh_screen()?;
            if self.should_quit  { break; }
        }
        Ok(())
    }

    fn evaluvate_event(&mut self, event: &Event) {
        if let Key(KeyEvent {
            code, modifiers, ..
        }) = event {

            match code {
                Char('q') if *modifiers == KeyModifiers::CONTROL => {
                    self.should_quit = true;
                }
                _=>(),
            }
        }
    }

    fn refresh_screen (&self) -> Result<(), Error> {
        let mut stdout = stdout();
        if self.should_quit {
            Terminal::clear_screen(&mut stdout)?;
        }else{
            Terminal::hide(&mut stdout)?;
            Terminal::draw_rows(&mut stdout)?;
            Terminal::show(&mut stdout)?;
        }
        stdout.flush()?;
        Ok(())
    }

    // Displayed on the begining of the editor page
    fn welcome_print() -> Result<(), Error> {
        let size = Terminal::size().unwrap();
        let center_x = size.0 / 3;
        let center_y = (size.1) / 3;
        let mut stdout = stdout();
        Terminal::move_cursor(&mut stdout, Position{x: center_x, y: center_y})?;
        Terminal::disp(&mut stdout, "Welcome Home Dear!!! \r \n")?;
        Terminal::move_cursor(&mut stdout, Position { x: center_x + 3, y: center_y + 1})?;
        Terminal::disp(&mut stdout, "Version 0.0.1")?;
        stdout.flush()?;
        Ok(())
    }
}
