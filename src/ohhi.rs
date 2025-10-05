pub fn check(array:Vec<u8>) -> (bool,String) {
    let array_size = array.len() as u8;
    let mut blue_number = 0;
    let mut red_number = 0;
    let mut consecutive_number:u8 = 0;
    let mut previous_number:u8 = 0;
    for item in array {
        if item == 1 {
            red_number += 1;
        }
        else if item == 2 {
            blue_number += 1;
        }
        if red_number > array_size / 2 {
            return (false,"Columns have an equal number of each color".to_string())
        }
        if blue_number > array_size / 2 {
            return (false,"Columns have an equal number of each color".to_string())
        }
        if item == previous_number && item != 0 {
            consecutive_number += 1;
            if consecutive_number > 1 {
                return (false,"Three same color tiles aren't allowed next to each other.".to_string())
            }
        }
        else {
            consecutive_number = 0;
        }
        previous_number = item;
    }
    (true,"".to_string())
}
pub fn check_array(array:Vec<Vec<u8>>) -> (bool,String,u8,bool,bool){
    let mut filled_rows:Vec<Vec<u8>> = Vec::new();
    let mut filled_collums:Vec<Vec<u8>> = Vec::new();
    let collums = get_collums_from_rows(array.to_owned());
    for (index,i) in array.to_owned().iter().enumerate() {
        if !check(i.to_owned()).0 {
            return (false,check(i.to_owned()).1,index as u8,true,false);
        }
        if !i.contains(&0) {
            filled_rows.push(i.to_owned());
        }
    }
    for (index,i) in collums.to_owned().iter().enumerate() {
        if !check(i.to_owned()).0 {
            return (false,check(i.to_owned()).1,index as u8,true,true);
        }
        if !i.contains(&0) {
            filled_collums.push(i.to_owned());
        }
    }


    let mut mut_array = filled_rows.to_owned();
    let mut mut_collums = filled_collums.to_owned();
    mut_array.dedup();
    mut_collums.dedup();
    if filled_rows.len() != mut_array.len() {
        return (false,"Rows have an equal number of each color".to_string(),0,false,false);
    }
    if filled_collums.len() != mut_collums.len() {
        return (false,"Columns have an equal number of each color".to_string(),0,false,false);
    }
    (true,"".to_string(),0,false,false)
}
fn get_collums_from_rows(array:Vec<Vec<u8>>) -> Vec<Vec<u8>>{
    if array.is_empty() {
        return Vec::new();
    }
    let rows = array.len();
    let cols = array[0].len();
    let mut result = vec![Vec::with_capacity(rows); cols];
    for row in array {
        for (col_idx, &value) in row.iter().enumerate() {
            result[col_idx].push(value);
        }
    }
    result
}
pub fn create_board(size:u8,state:u8) -> Vec<Vec<u8>>{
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
fn board_is_full(board:Vec<Vec<u8>>) -> bool{
    board.iter().all(|row| row.iter().all(|&x| x != 0))
}
pub fn update_board(board:Vec<Vec<u8>>,x:u8,y:u8,state:u8) -> Vec<Vec<u8>> {
    let mut new_board = board;
    new_board[y as usize][x as usize] = state;
    new_board
}
pub fn generate_board(size:u8,guides:u8) -> Vec<Vec<u8>>{
    let mut board = create_board(size,0);
    for i in 0..guides {
        let mut check:bool = true;
        while check {
            let temp_board = update_board(board.to_owned(),rand::random_range(0..size),rand::random_range(0..size),rand::random_range(1..3));
            if check_array(temp_board.to_owned()).0 {
                board = temp_board;
                check = false;
            }
        }

    }
    board
}
pub fn generate_easily_solvable_board(size:u8) -> Vec<Vec<u8>>{
    generate_board(size,size.pow(2)/3)
}
pub fn get_if_complete(board:Vec<Vec<u8>>) -> bool{
    check_array(board.to_owned()).0 && board_is_full(board.to_owned())
}
fn find_complete_board(size:u8) -> Vec<Vec<u8>>{
    let mut board = create_board(size,0);
    let mut pos:u8 = rand::random_range(0..size);
    let mut row_or_col:bool = false;
    let mut x_y:(u8,u8);
    while true {
        let temp_board: Vec<Vec<u8>>;
        if !row_or_col {
            x_y = (pos, rand::random_range(0..size));
        } else {
            x_y = (rand::random_range(0..size), pos);
        }
        let state = get_state(x_y.0,x_y.1,board.to_owned());
        temp_board = update_board(board.to_owned(), x_y.0, x_y.1, ((-1 + (state - 1) as i8).abs()+1) as u8);
        let check_resultset = check_array(temp_board.to_owned());
        if check_resultset.0 {
            pos = rand::random_range(0..size);
        } else {

            pos = check_resultset.2;
            row_or_col = check_resultset.4;
        }
        board = temp_board.to_owned();
        if board_is_full(board.to_owned()) && check_resultset.0 {
            break;
        }
    }
    board
}