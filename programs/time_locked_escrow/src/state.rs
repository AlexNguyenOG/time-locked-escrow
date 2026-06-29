use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Escrow {
    pub seed: u64,
    pub maker: Pubkey,
    pub amount: u64,
    pub bump: u8,
    /// Unix timestamp (seconds) recorded when the escrow was created.
    pub created_at: i64,
}
