use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_2022::{transfer_checked, TransferChecked},
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::{
    constants::{USER_SEED, VAULT_SEED},
    errors::VaultError,
    state::{User, Vault},
};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
    mint::token_program = token_program,
  )]
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
    seeds = [VAULT_SEED.as_bytes().as_ref(), mint.key().as_ref(), vault.seed.to_le_bytes().as_ref()],
    bump = vault.bump
  )]
    pub vault: Account<'info, Vault>,
    #[account(
      mut,
      seeds = [USER_SEED.as_bytes().as_ref(), user.key().as_ref()],
      bump = user_account.bump
    )]
    pub user_account: Account<'info, User>,
    #[account(
    associated_token::mint = mint,
    associated_token::authority = user,
    associated_token::token_program = token_program
  )]
    pub user_ata: InterfaceAccount<'info, TokenAccount>,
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

impl<'info> Withdraw<'info> {
    fn transfer_to_user(&mut self, amount: u64) -> Result<()> {
        let signer_seeds: [&[&[u8]]; 1] = [&[
            VAULT_SEED.as_bytes().as_ref(),
            self.mint.to_account_info().key.as_ref(),
            &self.vault.seed.to_le_bytes()[..],
            &[self.vault.bump],
        ]];

        let ctx = CpiContext::new_with_signer(
            self.token_program.to_account_info(),
            TransferChecked {
                from: self.vault_ata.to_account_info(),
                mint: self.mint.to_account_info(),
                to: self.user_ata.to_account_info(),
                authority: self.vault.to_account_info(),
            },
            &signer_seeds,
        );
        transfer_checked(ctx, amount, self.mint.decimals)?;

        self.user_account.amount.checked_sub(amount).unwrap();

        Ok(())
    }
}

pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
    require!(
        amount >= ctx.accounts.user_account.amount,
        VaultError::InsufficientFunds
    );

    ctx.accounts.transfer_to_user(amount)
}
