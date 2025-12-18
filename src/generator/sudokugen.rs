use crate::generator::rand;
use crate::sudoku_base::SudokuTable;

struct Digits {
    d: [u8; 10],
}

impl Digits {
    pub fn new() -> Digits {
        return Digits {
            d: [1, 0, 0, 0, 0, 0, 0, 0, 0, 0],
        };
    }
}

pub fn create_sudoku_puzzle(
    table: &SudokuTable,
    difficulty: u8,
    rstate: &mut rand::RState,
) -> SudokuTable {
    let removes: u32 = match difficulty {
        0 => 20,
        1 => 40,
        2 => 50,
        3 => 65,
        _ => 40,
    };

    let mut table = table.clone();
    let mut visited = [false; 81];
    let mut cvisited = 0;
    let mut removed = 0;

    let mut counter = 0;
    while removed < removes {
        if counter >= 81 - cvisited {
            break;
        }
        let random = rand::rand(rstate) % (81 - cvisited);
        let mut count = 0;
        let mut index = 0;
        for i in 0..81 {
            if !visited[i] {
                if count == random {
                    index = i;
                    break;
                }
                count += 1;
            }
        }
        let before = table.grid[index as usize];
        table.grid[index as usize] = 0;
        if solution_count(table) != 1 {
            table.grid[index as usize] = before;
            counter += 1;
        } else {
            removed += 1;
            counter = 0;
            cvisited += 1;
            visited[index] = true;
        }
    }

    return table;
}

pub fn solution_count(table: SudokuTable) -> usize {
    let mut scount: usize = 0;
    let mut ctable = table;
    recursive_solution_count(&mut ctable, 0, &mut scount);
    return scount;
}

fn recursive_solution_count(table: &mut SudokuTable, index: usize, scount: &mut usize) {
    if index >= table.grid.len() {
        if is_valid_table(table) {
            *scount += 1;
        }
        return;
    } else if table.grid[index] != 0 {
        recursive_solution_count(table, index + 1, scount);
    } else {
        for i in 1..=9 {
            if is_valid_play(i, index, table) {
                table.grid[index] = i;
                recursive_solution_count(table, index + 1, scount);
            }
            table.grid[index] = 0;
        }
    }
}

pub fn sudoku_solution(rstate: &mut rand::RState) -> SudokuTable {
    let mut table = SudokuTable::new();
    _ = recursive_backtrack_solve(&mut table, 0, rstate);
    return table;
}

fn recursive_backtrack_solve(
    table: &mut SudokuTable,
    index: usize,
    rstate: &mut rand::RState,
) -> bool {
    if index >= table.grid.len() {
        return is_valid_table(table);
    }
    let rand_digits = randomly_ordered_digits(rstate);
    for i in 0..rand_digits.len() {
        if is_valid_play(rand_digits[i], index, table) {
            table.grid[index] = rand_digits[i];
            if recursive_backtrack_solve(table, index + 1, rstate) {
                return true;
            }
            table.grid[index] = 0;
        }
    }
    return false;
}

fn is_valid_play(digit: u8, index: usize, table: &SudokuTable) -> bool {
    let row = index / 9;
    let col = index % 9;
    let brow = row / 3;
    let bcol = col / 3;

    let mut digits = Digits::new();
    for i in 0..9 {
        if row * 9 + i == index {
            digits.d[digit as usize] += 1;
        } else {
            digits.d[table.grid[row * 9 + i] as usize] += 1;
        }
    }
    for i in 1..digits.d.len() {
        if digits.d[i] > 1 {
            return false;
        }
    }

    digits = Digits::new();
    for i in 0..9 {
        if col + i * 9 == index {
            digits.d[digit as usize] += 1;
        } else {
            digits.d[table.grid[col + i * 9] as usize] += 1;
        }
    }
    for i in 1..digits.d.len() {
        if digits.d[i] > 1 {
            return false;
        }
    }

    digits = Digits::new();
    for i in 0..9 {
        if (brow * 3) + (bcol * 27) + (i % 3) + (i / 3) * 9 == index {
            digits.d[digit as usize] += 1;
        } else {
            digits.d[table.grid[(brow * 3) + (bcol * 27) + (i % 3) + (i / 3) * 9] as usize] += 1;
        }
    }
    for i in 1..digits.d.len() {
        if digits.d[i] > 1 {
            return false;
        }
    }

    return true;
}

fn randomly_ordered_digits(rstate: &mut rand::RState) -> [u8; 9] {
    let mut base = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    for _ in 0..(rand::rand(rstate) % 20 + 10) {
        let a = rand::rand(rstate) % 9;
        let mut b = rand::rand(rstate) % 9;
        while a == b {
            b = rand::rand(rstate) % 9;
        }
        let temp = base[a as usize];
        base[a as usize] = base[b as usize];
        base[b as usize] = temp;
    }
    return base;
}

pub fn is_valid_table(table: &SudokuTable) -> bool {
    const NUM_DIGITS: usize = 10;
    const ROW_SIZE: usize = 9;
    const COL_SIZE: usize = 9;
    const BIG_ROW_SIZE: usize = 3;
    const BIG_COL_SIZE: usize = 3;
    const SMOL_ROW_SIZE: usize = 3;
    const SMOL_COL_SIZE: usize = 3;

    for i in 0..COL_SIZE {
        let mut state = Digits::new();
        for j in 0..ROW_SIZE {
            state.d[table.grid[i * ROW_SIZE + j] as usize] += 1;
        }
        for j in 0..NUM_DIGITS {
            if state.d[j] != 1 {
                return false;
            }
        }
    }

    for i in 0..ROW_SIZE {
        let mut state = Digits::new();
        for j in 0..COL_SIZE {
            state.d[table.grid[j * ROW_SIZE + i] as usize] += 1;
        }
        for j in 0..NUM_DIGITS {
            if state.d[j] != 1 {
                return false;
            }
        }
    }
    for x in 0..BIG_COL_SIZE {
        for y in 0..BIG_ROW_SIZE {
            let mut state = Digits::new();
            for i in 0..SMOL_ROW_SIZE {
                for j in 0..SMOL_COL_SIZE {
                    let idx = (y * 3 + i) * 9 + (x * 3 + j);
                    state.d[table.grid[idx] as usize] += 1;
                }
            }
            for i in 0..NUM_DIGITS {
                if state.d[i] != 1 {
                    return false;
                }
            }
        }
    }
    return true;
}
