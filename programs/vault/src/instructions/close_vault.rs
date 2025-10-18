use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};

use crate::constants::VAULT_SEED;
use crate::state::Vault;

#[derive(Accounts)]
pub struct CloseVault<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
      mint::authority = admin,
      mint::token_program = token_program
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
      mut,
      close = admin,
      seeds = [VAULT_SEED.as_bytes().as_ref(), mint.key().as_ref(), vault.seed.to_le_bytes().as_ref()],
      bump = vault.bump
    )]
    pub vault: Account<'info, Vault>,

    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> CloseVault<'info> {
    fn close_vault(&mut self) -> Result<()> {
        Ok(())
    }
}

pub fn close_vault(ctx: Context<CloseVault>) -> Result<()> {
    ctx.accounts.close_vault()
}
