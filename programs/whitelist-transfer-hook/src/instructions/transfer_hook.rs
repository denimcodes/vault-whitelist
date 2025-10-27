use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount};

use crate::errors::WhitelistError;
use crate::state::WhitelistEntry;

#[derive(Accounts)]
pub struct TransferHook<'info> {
    #[account(
      associated_token::mint = mint,
      associated_token::authority = owner,
  )]
    pub source_token: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub destination_token: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: source token account owner, can be SystemAccount or PDA owned by another program
    pub owner: UncheckedAccount<'info>,
    /// CHECK: ExtraAccountMetaList Account,
    #[account(
      seeds = [b"extra-account-metas", mint.key().as_ref()],
      bump
  )]
    pub extra_account_meta_list: UncheckedAccount<'info>,
    #[account(
      seeds = [b"whitelist", mint.key().as_ref(), owner.key().as_ref()],
      bump = sender_whitelist_entry.bump
    )]
    pub sender_whitelist_entry: Account<'info, WhitelistEntry>,
    #[account(
      seeds = [b"whitelist", mint.key().as_ref(), destination_token.owner.key().as_ref()],
      bump = sender_whitelist_entry.bump
    )]
    pub recipient_whitelist_entry: Account<'info, WhitelistEntry>,
}

impl<'info> TransferHook<'info> {
    fn transfer_hook(&mut self) -> Result<()> {
        require!(
            self.sender_whitelist_entry.is_whitelisted,
            WhitelistError::SenderNotWhitelisted
        );

        require!(
            self.recipient_whitelist_entry.is_whitelisted,
            WhitelistError::RecipientNotWhitelisted
        );

        msg!("Transfer approved: both parties whitelisted");
        Ok(())
    }
}

pub fn handler(ctx: Context<TransferHook>) -> Result<()> {
    ctx.accounts.transfer_hook()
}
