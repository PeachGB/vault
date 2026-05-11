use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{self, Mint, TokenAccount, TokenInterface, TransferChecked},
};

use crate::state::VaultState;

#[derive(Accounts)]
pub struct Deposit<'info> {
    #[account(mut)]
    pub owner: Signer<'info>,
    #[account(constraint = vault_state.mint == mint.key())]
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(mut,
      seeds = [b"vault_state", owner.key().as_ref()],
      bump = vault_state.bump,
      has_one = owner,
    )]
    pub vault_state: Account<'info, VaultState>,
    #[account(mut,
      associated_token::mint = mint,
      associated_token::authority = vault_state,
      associated_token::token_program = token_program,
    )]
    pub vault_token_acc: InterfaceAccount<'info, TokenAccount>,
    #[account(mut, associated_token::authority = owner, associated_token::mint = mint)]
    pub owner_token_acc: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    if amount == 0 {
        return err!(crate::errors::Error::InvalidAmount);
    }
    let decimals = ctx.accounts.mint.decimals;
    let vault_state = &mut ctx.accounts.vault_state;
    let Some(amnt) = vault_state.amount.checked_add(amount) else {
        return err!(crate::errors::Error::Overflow);
    };
    vault_state.amount = amnt;

    let cpi_accounts = TransferChecked {
        mint: ctx.accounts.mint.to_account_info(),
        from: ctx.accounts.owner_token_acc.to_account_info(),
        to: ctx.accounts.vault_token_acc.to_account_info(),
        authority: ctx.accounts.owner.to_account_info(),
    };

    let cpi_program = ctx.accounts.token_program.to_account_info();

    let cpi_context = CpiContext::new(cpi_program, cpi_accounts);
    token_interface::transfer_checked(cpi_context, amount, decimals)?;

    Ok(())
}
