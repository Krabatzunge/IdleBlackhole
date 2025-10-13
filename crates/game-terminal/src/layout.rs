use std::io;

use crate::App;

pub struct Layout {
    pub width: u16,
    pub sidebar_width: u16,
    pub content_left: u16,
    pub content_top: u16,
    pub content_width: u16,
    pub content_height: u16,
    pub status_row: u16,
}

impl Layout {
    pub fn compute(app: &App) -> io::Result<Self> {
        let (width, height) = crossterm::terminal::size()?;
        let sidebar_width = app.sidebar_width(width);
        let content_top = 1;
        let status_row = height.saturating_sub(1);
        let content_height = status_row.saturating_sub(content_top);
        let content_left = sidebar_width.saturating_add(2);
        let content_width = width.saturating_sub(content_left).saturating_sub(1);

        Ok(Self {
            width,
            sidebar_width,
            content_left,
            content_top,
            content_width,
            content_height,
            status_row,
        })
    }

    pub fn content_right(&self) -> u16 {
        self.content_left.saturating_add(self.content_width)
    }

    pub fn content_bottom(&self) -> u16 {
        self.content_top.saturating_add(self.content_height)
    }
}
