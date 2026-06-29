pub const LOCK_DURATION_MINUTES: i64 = 5;
pub const LOCK_DURATION_SECONDS: i64 = LOCK_DURATION_MINUTES * 60;

pub fn run() {
    println!("--- Drill 3: constants ---");
    println!("LOCK_DURATION_SECONDS = {}", LOCK_DURATION_SECONDS);
    println!("LOCK_DURATION_MINUTES = {}", LOCK_DURATION_MINUTES);
}
