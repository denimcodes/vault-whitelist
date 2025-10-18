use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_2022::{transfer_checked, TransferChecked},
    token_interface::{Mint, TokenAccount, TokenInterface},
};

use crate::{
    constants::{USER_SEED, VAULT_SEED},
    state::{User, Vault},
};

#[derive(Accounts)]
pub struct Deposit<'info> {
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
    init_if_needed,
    payer = user,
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

impl<'info> Deposit<'info> {
    fn transfer_to_vault(&mut self, amount: u64) -> Result<()> {
        let ctx = CpiContext::new(
            self.token_program.to_account_info(),
            TransferChecked {
                from: self.user_ata.to_account_info(),
                mint: self.mint.to_account_info(),
                to: self.vault_ata.to_account_info(),
                authority: self.user.to_account_info(),
            },
        );
        transfer_checked(ctx, amount, self.mint.decimals)?;

        self.user_account.amount.checked_add(amount).unwrap();

        Ok(())
    }
}

pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
    ctx.accounts.transfer_to_vault(amount)
}
