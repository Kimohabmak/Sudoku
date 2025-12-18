#[derive(Clone, Copy)]
pub struct SudokuTable {
    pub prob: [u16; 9 * 9],
    pub grid: [u8; 9 * 9],
}

impl SudokuTable {
    pub fn new() -> SudokuTable {
        SudokuTable {
            prob: [0; 81],
            grid: [0; 81],
        }
    }
}

pub fn show_table(table: &SudokuTable) {
    // ANSI color codes
    // const BACKGROUND_WHITE: &str = "\x1b[48;5;250m";
    const BACKGROUND_WHITE: &str = "";
    const BRIGHT_BLUE: &str = "\x1b[38;5;231m"; // Thick borders
    const DARK_BLUE: &str = "\x1b[38;5;240m"; // Thin borders (very dark blue)
    const DIM: &str = "\x1b[38;5;240m"; // Candidates (dimmed)
    const CYAN: &str = "\x1b[38;5;82m"; // Actual digits
    const RESET: &str = "\x1b[0m";

    fn ds(c: u16, d: u8) -> char {
        if c & (1 << d) != 0 {
            char::from_digit((d + 1) as u32, 10).unwrap()
        } else {
            ' '
        }
    }

    eprintln!(
        "{BACKGROUND_WHITE}{BRIGHT_BLUE}++===========================================================================================++{RESET}"
    );
    // Loop over the 3 block rows
    for block_row in 0..3 {
        // Each block row has 3 cells vertically
        for cell_row in 0..3 {
            // Each cell has 3 mini-rows (top, middle, bottom)
            for mini_row in 0..3 {
                // Loop over the 3 block columns
                for block_col in 0..3 {
                    // Each block has 3 cells horizontally
                    for cell_col in 0..3 {
                        let row = block_row * 3 + cell_row;
                        let col = block_col * 3 + cell_col;
                        let idx = row * 9 + col;

                        // Vertical separator at the start of a block
                        if cell_col == 0 {
                            print!("{BACKGROUND_WHITE}{BRIGHT_BLUE}||{RESET}");
                        } else {
                            print!("{BACKGROUND_WHITE}{DARK_BLUE}|{RESET}");
                        }

                        // Print 9 characters for this cell
                        if table.grid[idx] != 0 {
                            // Cell has actual number - center it in the middle row
                            if mini_row == 1 {
                                print!(
                                    "{BACKGROUND_WHITE}    {CYAN}{}{RESET}    ",
                                    table.grid[idx]
                                );
                            } else {
                                print!("{BACKGROUND_WHITE}         {RESET}");
                            }
                        } else {
                            // Cell empty: print 3 candidates for this mini-row, spaced out across 9 chars
                            print!("{BACKGROUND_WHITE}{DIM}");
                            for mini_col in 0..3 {
                                let bit = mini_row * 3 + mini_col;
                                print!(" {} ", ds(table.prob[idx], bit as u8));
                            }
                            print!("{RESET}");
                        }
                    }
                }
                println!("{BACKGROUND_WHITE}{BRIGHT_BLUE}||{RESET}"); // end of mini-row
            }

            // Horizontal separator between cells within a block (except after last cell in block)
            if cell_row < 2 {
                println!(
                    "{BACKGROUND_WHITE}{BRIGHT_BLUE}||{DARK_BLUE}---------+---------+---------{BRIGHT_BLUE}||{DARK_BLUE}---------+---------+---------{BRIGHT_BLUE}||{DARK_BLUE}---------+---------+---------{BRIGHT_BLUE}||{RESET}"
                );
            }
        }

        // Horizontal separator after each block row (except the last)
        if block_row < 2 {
            println!(
                "{BACKGROUND_WHITE}{BRIGHT_BLUE}||=============================**=============================**=============================||{RESET}"
            );
        }
    }

    eprintln!(
        "{BACKGROUND_WHITE}{BRIGHT_BLUE}++===========================================================================================++{RESET}"
    );
}
