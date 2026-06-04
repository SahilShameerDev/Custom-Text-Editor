use crossterm::execute;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType, size};
use crossterm::cursor::{MoveTo};
use std::io::stdout;

pub struct Terminal {}

impl Terminal {
    pub fn intialize() -> Result<(), std::io::Error>  {
        enable_raw_mode()?;
        Self::clear_screen()
    }

    pub fn terminate() -> Result<(), std::io::Error> {
        let size = size()?;
        execute!(stdout(), MoveTo(0, size.1));
        disable_raw_mode()
    }

    pub fn clear_screen() -> Result<(), std::io::Error> {
        let mut stdout = stdout();
        execute!(stdout, Clear(ClearType::All))?;
        Self::draw_rows();
        Ok(())
    }
    pub fn draw_rows() {
        let mut stdout = stdout();
        let size = size().unwrap();
        for i in 0..size.1 {
            execute!(stdout, MoveTo(0,i));
            print!("~");
        }
        execute!(stdout, MoveTo(1,0));
    }
}