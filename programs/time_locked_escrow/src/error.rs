use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Only the escrow maker can do this")]
    Unauthorized,
    #[msg("Escrow is still time-locked; wait 5 minutes after creation")]
    EscrowStillLocked,
}
