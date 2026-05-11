use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::state::VaultState;

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,

    pub mint: InterfaceAccount<'info, Mint>,
    #[account(init,
      payer = owner,
      space = 8 + 32 + 32 + 8 + 1,
      seeds = [b"vault_state", owner.key().as_ref()],
      bump,
    )]
    pub vault_state: Account<'info, VaultState>,
    #[account(
      init,
      payer = owner,
      associated_token::mint = mint,
      associated_token::authority = vault_state,
      associated_token::token_program = token_program,

    )]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub owner_token_account: InterfaceAccount<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Interface<'info, TokenInterface>,

    pub system_program: Program<'info, System>,
}

pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
    let vault_state = &mut ctx.accounts.vault_state;
    vault_state.owner = ctx.accounts.owner.key();
    vault_state.mint = ctx.accounts.mint.key();
    vault_state.bump = ctx.bumps.vault_state;
    vault_state.amount = 0;
    Ok(())
}
