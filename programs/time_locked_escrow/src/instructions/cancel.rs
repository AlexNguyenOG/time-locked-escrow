use anchor_lang::prelude::*;

use crate::constants::{ESCROW_SEED, LOCK_DURATION_SECONDS};
use crate::error::ErrorCode;
use crate::state::Escrow;

#[derive(Accounts)]
pub struct Cancel<'info> {
    #[account(
        mut,
        close = maker,
        seeds = [ESCROW_SEED, maker.key().as_ref(), &escrow.seed.to_le_bytes()],
        bump = escrow.bump,
        has_one = maker @ ErrorCode::Unauthorized,
    )]
    pub escrow: Account<'info, Escrow>,

    #[account(mut)]
    pub maker: Signer<'info>,
}

pub fn handler(ctx: Context<Cancel>) -> Result<()> {
    let escrow = &ctx.accounts.escrow;

    let clock = Clock::get()?;
    let elapsed = clock.unix_timestamp - escrow.created_at;
    if elapsed < LOCK_DURATION_SECONDS {
        let remaining = LOCK_DURATION_SECONDS - elapsed;
        msg!("Too early to cancel. Wait another {} seconds.", remaining);

    }


    require!(
        elapsed >= LOCK_DURATION_SECONDS,
        ErrorCode::EscrowStillLocked
    );

    Ok(())
}
