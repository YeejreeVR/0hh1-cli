use std::io::Write;
use colored::Colorize;
use ohhi::check_array;
use crate::generateboard::create_all_good_boards;

mod ohhi;
mod generateboard;

fn main() {
    //play()
    for i in 2..8 {
        create_all_good_boards(2*i);
    }
}
fn play() {
    let size = get_input("Pick board size multiple of 2: ");
    let mut message = "Welcome to Ohh1!".to_string();
    let mut board = generateboard::create_solvable_board(size);
    loop {
        clear();
        println!("{}",message);

        display_board(board.to_owned());
        let x = get_input("X position: ") -1;
        let y = get_input("Y position: ") -1;
        let state = get_input("State: ");
        board = generateboard::update_board(board, x, y, state);
        let check = check_array(board.to_owned());
        if !check.0 {
            message = check.1;
        }
        else if ohhi::get_if_complete(board.to_owned()) {
            println!("Congratulations! You have solved the board!");
            break;
        }
    }
}
fn clear() {
    std::process::Command::new("clear").output().unwrap();
}
fn get_input(message:&str) -> u8 {
    let mut input = String::new();
    print!("{}",message);
    std::io::stdout().flush().unwrap();
    std::io::stdin().read_line(&mut input).unwrap();
    input.trim().parse::<u8>().unwrap()
}
fn display_board(board:Vec<Vec<u8>>) {
    let board_size = (board.len() as f64).sqrt() as u8;
    for i in board {
        for j in i {
            if j == 0 {
                print!("{}","■ ".bright_black().bold());
            }
            else if j == 1 {
                print!("{}","■ ".red().bold());
            }
            else {
                print!("{}","■ ".blue().bold());
            }
        }
        println!();
    }
}
fn update_board(board:Vec<Vec<u8>>,x:u8,y:u8,state:u8) -> Vec<Vec<u8>> {
    let mut new_board = board;
    new_board[x as usize][y as usize] = state;
    new_board
}