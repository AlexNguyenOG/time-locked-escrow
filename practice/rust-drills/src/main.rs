pub mod constants;
pub mod if_else;
pub mod mutability;
pub mod references;

fn main() {

    mutability::run();
    references::run();
    constants::run();
    if_else::run();

   
}
