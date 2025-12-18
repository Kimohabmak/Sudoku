use crate::{
    generator::sudokugen::is_valid_table,
    sudoku_base::{SudokuTable, show_table},
};

pub fn main_menu() -> u8 {
    eprint!("\x1b[2J\x1b[H");
    print!(
        "+---------------------------------------------------------------------------------------------+\n"
    );
    print!(
        "|                                                                                             |\n"
    );
    print!(
        "|                                           Sudoku                                            |\n"
    );
    print!(
        "|                                                                                             |\n"
    );
    print!(
        "+---------------------------------------------------------------------------------------------+\n\n\n"
    );
    let mut diff: u8 = 255;
    while diff > 4 {
        eprint!("Enter difficulty [0-3] (quit: 4): ");
        let mut buf = String::new();
        std::io::stdin()
            .read_line(&mut buf)
            .expect("Couldn't read from terminal.");
        let res = buf.trim().parse();
        diff = match res {
            Ok(value) => value,
            Err(_) => 255,
        };
    }
    return diff;
}

pub fn play_sudoku(incomplete: &SudokuTable, solution: &SudokuTable) {
    let mut wrong_flag = false;
    let mut quit_flag = false;
    let mut incomplete = incomplete.clone();
    'outer: while !is_valid_table(&incomplete) {
        eprint!("\x1b[2J\x1b[H");
        show_table(&incomplete);
        let mut col: usize;
        let mut row: usize;
        let mut digit: u8;
        loop {
            let mut user_input = String::new();
            if wrong_flag {
                println!("Wrong.");
            }
            eprint!("Enter play [col,row,digit] or \"quit\": ");
            std::io::stdin()
                .read_line(&mut user_input)
                .expect("fn play_sudoku(): Couldn't read from stdin.");
            if user_input.trim() == "quit" {
                quit_flag = true;
                break 'outer;
            }
            let parts: Vec<&str> = user_input.split(',').collect();
            println!("{:?}", parts);
            if parts.len() != 3 {
                continue;
            }
            let cres = parts[0].trim().parse();
            if cres.is_err() {
                continue;
            }
            col = cres.unwrap();
            if col < 1 || col > 9 {
                continue;
            }
            let rres = parts[1].trim().parse();
            if rres.is_err() {
                continue;
            }
            row = rres.unwrap();
            if row < 1 || row > 9 {
                continue;
            }
            let dres = parts[2].trim().parse();
            if dres.is_err() {
                continue;
            }
            digit = dres.unwrap();
            if digit < 1 || digit > 9 {
                continue;
            }
            println!("col: {col}, row {row}, digit {digit}");
            println!("Index: {}", (col - 1) + (row - 1) * 9);
            if solution.grid[(col - 1) + (row - 1) * 9] == digit {
                incomplete.grid[(col - 1) + (row - 1) * 9] = digit;
                wrong_flag = false;
                break;
            } else {
                wrong_flag = true;
                break;
            }
        }
    }
    if !quit_flag {
        eprint!("\x1b[2J\x1b[H");
        show_table(&incomplete);
        println!("You win\nPress enter... ");
        let mut buf = String::new();
        std::io::stdin().read_line(&mut buf).expect("");
    }
}
