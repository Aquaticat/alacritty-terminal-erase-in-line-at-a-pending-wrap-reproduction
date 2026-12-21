//! Reproduction probe for erase-in-line right at a pending wrap after a full-width row.
//!
//! DEC STD 070 D.6.1 says ERASE IN LINE resets the Last Column Flag, so after
//! `CSI K` the next printable character starts at the cursor's column instead
//! of wrapping to the next row.

use alacritty_terminal::event::{Event, EventListener};
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::test::TermSize;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;

struct Listener;

impl EventListener for Listener {
    fn send_event(&self, _event: Event) {}
}

fn advance(bytes: &[u8]) -> Term<Listener> {
    let size = TermSize::new(24, 3);
    let mut term: Term<Listener> = Term::new(Config::default(), &size, Listener);
    let mut processor: Processor = Processor::new();
    processor.advance(&mut term, bytes);
    term
}

fn row_text(term: &Term<Listener>, line: usize, columns: usize) -> String {
    let grid = term.grid();
    (0..columns)
        .map(|column| grid[Line(line as i32)][Column(column)].c)
        .collect()
}

#[test]
fn control_short_row_then_erase_then_print_stays_on_row() {
    let term = advance(b"12345678901234567890123\x1b[KX");
    assert_eq!(
        row_text(&term, 0, 24),
        "12345678901234567890123X",
        "a row one column short keeps X on row 0"
    );
    assert_eq!(row_text(&term, 1, 24), "                        ");
}

#[test]
fn erase_in_line_at_a_pending_wrap_lets_x_replace_the_last_cell() {
    let term = advance(b"123456789012345678901234\x1b[KX");
    assert_eq!(
        row_text(&term, 0, 24),
        "12345678901234567890123X",
        "after a full-width row and CSI K, X should replace the last cell on row 0"
    );
    assert_eq!(
        row_text(&term, 1, 24),
        "                        ",
        "X must not wrap to row 1"
    );
    assert_eq!(
        term.grid().cursor.point,
        Point::new(Line(0), Column(23)),
        "the cursor should stay at row 0, column 23"
    );
}
