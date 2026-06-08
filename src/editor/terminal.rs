use crossterm::queue;
use crossterm::style::Print;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType, size};
use crossterm::cursor::{MoveTo, Hide, Show};
use std::io::{Error, Stdout, Write, stdout};

// Position structure to store the position of the cursor.
#[derive(Copy, Clone)]
pub struct  Position {
    pub x: u16,
    pub y: u16
}

pub struct Terminal;

impl Terminal {
    pub fn intialize() -> Result<(), std::io::Error>  {
        enable_raw_mode()?;
        let mut stdout = stdout();
        Self::move_cursor(&mut stdout, Position { x: 0, y: 0 })?;
        Self::clear_screen(&mut stdout)?;
        stdout.flush()?;
        Ok(())
    }

    pub fn terminate() -> Result<(), std::io::Error> {
        let size = size()?;
        let mut stdout = stdout();
        Self::move_cursor(&mut stdout, Position { x: 0, y: size.1 })?;
        Terminal::disp(&mut stdout, "Goodbye!\r\n")?;
        stdout.flush()?;
        disable_raw_mode()
    }

    pub fn clear_screen(stdout: &mut Stdout) -> Result<(), std::io::Error> {
        queue!(stdout, Clear(ClearType::All))?;
        Ok(())
    }

    // pub fn clear_current_line(stdout: &mut Stdout) -> Result<(), std::io::Error> {
    //     queue!(stdout, Clear(ClearType::CurrentLine))?;
    //     Ok(())
    // }

    pub fn draw_rows(stdout: &mut Stdout) -> Result<(), std::io::Error> {
        let size = Self::size().unwrap();
        for i in 0..size.1 {
            Self::move_cursor(stdout, Position { x: 0, y: i })?;
            Self::disp(stdout,"~")?;
        }
        Self::move_cursor(stdout, Position { x: 0, y: 0 })?;
        stdout.flush()?;
        Ok(())
    }

    pub fn move_cursor(stdout: &mut Stdout, pos:Position) -> Result<(), std::io::Error> {
        queue!(stdout, MoveTo(pos.x,pos.y))?;
        Ok(())
    }

    pub fn hide(stdout: &mut Stdout) -> Result<(), std::io::Error>{
        queue!(stdout, Hide)?;
        Ok(())
    }

    pub fn show(stdout: &mut Stdout) -> Result<(), std::io::Error>{
        queue!(stdout, Show)?;
        Ok(())
    }

    pub fn disp(stdout: &mut Stdout, text:&str) -> Result<(), std::io::Error> {
        queue!(stdout, Print(text))?;
        Ok(())
    }

    pub fn size() -> Result<(u16, u16), Error> {
        let size = size()?;
        Ok((size.0, size.1))
    }

}