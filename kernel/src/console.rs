use crate::frame_buffer::{FONT_SIZE, FrameBuffer};

const MARGIN_X: u32 = 20;
const MARGIN_Y: u32 = 20;

pub struct Console {
    frame_buffer: FrameBuffer,
    nrows: u32,
    ncols: u32,
    cursor_row: u32,
    cursor_col: u32,
    text_buffer: [[char; 100]; 100], // 2D ring buffer
    buffer_top: u32,
}

impl Console {
    pub fn new(frame_buffer: FrameBuffer) -> Console {
        let nrows: u32 = (frame_buffer.height - MARGIN_Y * 2) / FONT_SIZE;
        let ncols: u32 = (frame_buffer.width - MARGIN_X * 2) / FONT_SIZE;

        frame_buffer.clear();

        Console {
            frame_buffer,
            nrows,
            ncols,
            cursor_row: 0,
            cursor_col: 0,
            text_buffer: [[' '; 100]; 100],
            buffer_top: 0,
        }
    }

    #[inline]
    fn x_coordinate(&self, col: u32) -> u32 {
        // x coordinate of the frame_buffer
        MARGIN_X + col * FONT_SIZE
    }

    #[inline]
    fn y_coordinate(&self, row: u32) -> u32 {
        // y coordinate of the frame_buffer
        MARGIN_Y + row * FONT_SIZE
    }

    #[inline]
    fn row_index(&self, row: u32) -> usize {
        // column index of the text_buffer
        ((self.buffer_top + row) % self.nrows) as usize
    }

    fn scroll_down(&mut self) {
        self.buffer_top = (self.buffer_top + 1) % self.nrows;

        // clear the last line
        self.text_buffer[self.row_index(self.nrows - 1)][0..self.ncols as usize].fill(' ');

        // Instead of redrawing every glyph, shift the framebuffer pixels directly.
        self.frame_buffer
            .scroll_up(MARGIN_Y, MARGIN_Y + self.nrows * FONT_SIZE, FONT_SIZE);
    }
}

impl core::fmt::Write for Console {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        for c in s.chars() {
            if c != '\n' {
                self.text_buffer[self.row_index(self.cursor_row)][self.cursor_col as usize] = c;
                self.frame_buffer.write_char(
                    self.x_coordinate(self.cursor_col),
                    self.y_coordinate(self.cursor_row),
                    c,
                );
            }

            if (self.cursor_col + 1 < self.ncols) && c != '\n' {
                self.cursor_col += 1;
            } else if self.cursor_row == self.nrows - 1 {
                // Reached the bottom line.
                self.scroll_down();
                self.cursor_col = 0;
            } else {
                self.cursor_col = 0;
                self.cursor_row += 1;
            }
        }
        Ok(())
    }
}
