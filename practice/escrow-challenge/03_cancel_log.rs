if elapsed < LOCK_DURATION_SECONDS {
let remaining = LOCK_DURATION_SECONDS - elapsed;
msg!("Too early to cancel. Wait another {} seconds.", remaining);
}