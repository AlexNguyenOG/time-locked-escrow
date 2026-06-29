pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

pub use instructions::cancel;
pub use instructions::make;
pub use instructions::take;

// Anchor needs these at the crate root when account structs live in submodules.
#[doc(hidden)]
pub mod __client_accounts_make {
    pub use crate::instructions::make::__client_accounts_make::*;
}

#[doc(hidden)]
pub mod __client_accounts_cancel {
    pub use crate::instructions::cancel::__client_accounts_cancel::*;
}

#[doc(hidden)]
pub mod __client_accounts_take {
    pub use crate::instructions::take::__client_accounts_take::*;
}

declare_id!("CMgWKXT5Z3d1ZL3rf12R8ZDGbi8gEdy5ajsh7qtZb8Dn");

#[program]
pub mod time_locked_escrow {
    use super::*;

    /// Create a new escrow and lock SOL until someone takes it or the maker cancels.
    pub fn make(ctx: Context<Make>, seed: u64, amount: u64) -> Result<()> {
        make::handler(ctx, seed, amount)
    }

    /// Maker gets their SOL back — only after the 5-minute lock expires.
    pub fn cancel(ctx: Context<Cancel>) -> Result<()> {
        cancel::handler(ctx)
    }

    /// Taker pays the maker and receives the escrow account (with the locked SOL).
    pub fn take(ctx: Context<Take>) -> Result<()> {
        take::handler(ctx)
    }
}
