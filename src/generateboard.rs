use std::fmt::format;
use rand::random_range;
use crate::ohhi::{check, check_array};

pub fn create_board(size:u8, state:u8) -> Vec<Vec<u8>>{
    let mut return_value:Vec<Vec<u8>> = Vec::with_capacity(2);
    for i in 0..size {
        let mut row:Vec<u8> = Vec::with_capacity(size as usize);
        for j in 0..size {
            row.push(state);
        }
        return_value.push(row);
    }
    return_value
}
fn get_state(x:u8,y:u8,board:Vec<Vec<u8>>) -> u8 {
    board[x as usize][y as usize]
}
pub fn board_is_full(board:Vec<Vec<u8>>) -> bool{
    board.iter().all(|row| row.iter().all(|&x| x != 0))
}
pub fn update_board(board:Vec<Vec<u8>>,x:u8,y:u8,state:u8) -> Vec<Vec<u8>> {
    let mut new_board = board;
    new_board[y as usize][x as usize] = state;
    new_board
}

fn get_correct_row_size(size:u8) -> u32{
    let map = std::collections::HashMap::from([(2,2),(4,6),(6,14),(8,34),(10,84),(12,208),(14,518),(16,1296),(18,3254),(20,8196)]);
    map.get(&size).unwrap().to_owned() as u32
}
fn get_correct_board_size(size:u8) -> u32{
    let map = std::collections::HashMap::from([(2,2),(4,72),(6,14),(8,34),(10,84),(12,208),(14,518),(16,1296),(18,3254),(20,8196)]);
    map.get(&size).unwrap().to_owned() as u32
}
pub fn find_all_good_rows(size:u8) -> Vec<Vec<u8>>{
    let mut good_rows:Vec<Vec<u8>> = Vec::new();
    loop {
        let mut row = crate::ohhi::create_row_or_col(size, 1);
        for i in 0..size/2 {
            let r = random_range(0..size);
            if row[r as usize] == 1 {
                row[r as usize] = 2;
            }
        }
        if check(row.to_owned()).0 && !good_rows.contains(&row){
            good_rows.push(row);
        }
        if good_rows.len() ==  get_correct_row_size(size) as usize {
            break;
        }
    }
    good_rows
}
pub fn create_solvable_board(size:u8) -> Vec<Vec<u8>> {
    let mut board = crate::ohhi::create_saved_board(size);
    let mut temp_board;
    let mut i =0;
    loop {
        if i as f64>(size.pow(2)as f64*0.7) {
            break;
        }
        let x = random_range(0..size);
        let y = random_range(0..size);
        let state = get_state(x,y,board.to_owned());
        if state != 0 {
            temp_board = update_board(board.to_owned(), x, y, 0);
            if  crate::ohhi::board_can_be_solved(board.to_owned()) {
                board = temp_board.to_owned();
                i+=1;
            }
        }
    }
    board
}
fn quick_check_board_optimized(board: &[Vec<u8>], correct_rows_set: &std::collections::HashSet<Vec<u8>>) -> bool {
    // Check rows
    for row in board {
        if !correct_rows_set.contains(row) {
            return false;
        }
    }

    // Check columns
    if board.is_empty() {
        return true;
    }

    let size = board.len();
    for col_idx in 0..size {
        let mut col = Vec::with_capacity(size);
        for row in board {
            col.push(row[col_idx]);
        }
        if !correct_rows_set.contains(&col) {
            return false;
        }
    }

    true
}
fn create_good_board_fast(size:u8) -> Vec<Vec<u8>> {
    use std::collections::HashSet;

    let good_rows = find_all_good_rows(size);
    let good_rows_set: HashSet<Vec<u8>> = good_rows.iter().cloned().collect();
    let good_rows_len = good_rows.len();

    loop {
        let mut board = Vec::with_capacity(size as usize);
        for _ in 0..size {
            board.push(good_rows[random_range(0..good_rows_len)].clone());
        }

        if quick_check_board_optimized(&board, &good_rows_set) {
            return board;
        }
    }
}
pub fn create_all_good_boards(size:u8) -> Vec<Vec<Vec<u8>>> {
    use std::collections::HashSet;

    let good_rows = find_all_good_rows(size);
    let good_rows_set: HashSet<Vec<u8>> = good_rows.iter().cloned().collect();
    let good_rows_len = good_rows.len();
    let mut boards:Vec<Vec<Vec<u8>>> = Vec::new();
    while boards.len() < 70 {
        let mut board = Vec::with_capacity(size as usize);
        for _ in 0..size {
            board.push(good_rows[random_range(0..good_rows_len)].clone());
        }

        if quick_check_board_optimized(&board, &good_rows_set) && !boards.contains(&board) {
            boards.push(board);
        }
        println!("{:?}",boards.len());

    }
    std::fs::write(format!("{size}x{size}.txt"),serde_json::to_string(&boards).unwrap()).unwrap();
    boards
}
