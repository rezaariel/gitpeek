mod commands;
mod display;
mod git;
mod tui;

pub fn main() {
    git::check_repo();
}
