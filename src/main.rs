mod generator;
mod sudoku_base;
mod ui;

fn main() {
    loop {
        let mut state = generator::rand::RState::new();
        let diff = ui::main_menu();
        if diff == 4 {
            eprint!("\x1b[2J\x1b[H");
            break;
        }
        let sol = generator::sudokugen::sudoku_solution(&mut state);
        let inc = generator::sudokugen::create_sudoku_puzzle(&sol, diff, &mut state);
        ui::play_sudoku(&inc, &sol);
    }
}
