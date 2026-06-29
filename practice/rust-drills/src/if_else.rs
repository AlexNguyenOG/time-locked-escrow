pub fn run() {
    println!("--- Drill 4: if else ---");
    let elapsed_time: i64 = 120;
    let locked_seconds: i64 = 300;

    if elapsed_time < locked_seconds {
        let remaining_time: i64 = locked_seconds - elapsed_time;
        println!("Please wait {} more seconds", remaining_time);
    } else {
        println!("Escrow is unlocked");
    }
}