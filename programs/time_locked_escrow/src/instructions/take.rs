use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

use crate::constants::ESCROW_SEED;
use crate::error::ErrorCode;
use crate::state::Escrow;

#[derive(Accounts)]
pub struct Take<'info> {
    #[account(
        mut,
        close = taker,
        seeds = [ESCROW_SEED, escrow.maker.as_ref(), &escrow.seed.to_le_bytes()],
        bump = escrow.bump,
    )]
    pub escrow: Account<'info, Escrow>,

    /// CHECK: receives the locked SOL when the escrow is taken.
    #[account(mut, address = escrow.maker @ ErrorCode::Unauthorized)]
    pub maker: UncheckedAccount<'info>,

    #[account(mut)]
    pub taker: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Take>) -> Result<()> {
    let escrow = &ctx.accounts.escrow;
    let amount = escrow.amount;

    let cpi_accounts = Transfer {
        from: ctx.accounts.taker.to_account_info(),
        to: ctx.accounts.maker.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.system_program.key(), cpi_accounts);
    system_program::transfer(cpi_ctx, amount)?;

    Ok(())
}
