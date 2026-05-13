use anchor_lang::prelude::*;

declare_id!("A6UDzzqWKydwPvQMXECidfDYcnaVrjf2715ACJcGLNgw");

pub mod constants;
pub mod errors;
pub mod instructions;
pub mod state;

use crate::instructions::*;

#[program]
mod vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        instructions::initialize(ctx)
    }
    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit(ctx, amount)
    }
    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::withdraw(ctx, amount)
    }
}

#[cfg(test)]
mod tests;
