use anchor_lang::prelude::*;
use anchor_lang::system_program::{self, Transfer};

use crate::constants::ESCROW_SEED;
use crate::state::Escrow;

#[derive(Accounts)]
#[instruction(seed: u64, amount: u64)]
pub struct Make<'info> {
    #[account(
        init,
        payer = maker,
        space = 8 + Escrow::INIT_SPACE,
        seeds = [ESCROW_SEED, maker.key().as_ref(), &seed.to_le_bytes()],
        bump,
    )]
    pub escrow: Account<'info, Escrow>,

    #[account(mut)]
    pub maker: Signer<'info>,

    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<Make>, seed: u64, amount: u64) -> Result<()> {
    let escrow = &mut ctx.accounts.escrow;

    escrow.seed = seed;
    escrow.maker = ctx.accounts.maker.key();
    escrow.amount = amount;
    escrow.bump = ctx.bumps.escrow;

    let clock = Clock::get()?;
    escrow.created_at = clock.unix_timestamp;

    msg!(
        "Escrow created: maker={}, amount={}, seed={}",
        escrow.maker,
        escrow.amount,
        escrow.seed
    );

    let cpi_accounts = Transfer {
        from: ctx.accounts.maker.to_account_info(),
        to: ctx.accounts.escrow.to_account_info(),
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.system_program.key(), cpi_accounts);
    system_program::transfer(cpi_ctx, amount)?;

    Ok(())
}
