use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::constants::VAULT_SEED;
use crate::state::Vault;

#[derive(Accounts)]
#[instruction(seed: u8)]
pub struct InitVault<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
      mint::authority = admin,
      mint::token_program = token_program
    )]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
      init,
      payer = admin,
      space = Vault::DISCRIMINATOR.len() + Vault::INIT_SPACE,
      seeds = [VAULT_SEED.as_bytes().as_ref(), mint.key().as_ref(), seed.to_le_bytes().as_ref()],
      bump
    )]
    pub vault: Account<'info, Vault>,
    #[account(
    associated_token::mint = mint,
    associated_token::authority = vault,
    associated_token::token_program = token_program
  )]
    pub vault_ata: InterfaceAccount<'info, TokenAccount>,

    pub associated_token_program: Program<'info, AssociatedToken>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitVault<'info> {
    fn init_vault(&mut self, seed: u8, bumps: InitVaultBumps) -> Result<()> {
        self.vault.set_inner(Vault {
            seed,
            mint: self.mint.key(),
            bump: bumps.vault,
        });
        Ok(())
    }
}

pub fn init_vault(ctx: Context<InitVault>, seed: u8) -> Result<()> {
    ctx.accounts.init_vault(seed, ctx.bumps)
}
