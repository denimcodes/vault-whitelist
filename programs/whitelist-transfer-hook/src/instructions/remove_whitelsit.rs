use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;

use crate::state::WhitelistEntry;

#[derive(Accounts)]
pub struct RemoveWhitelist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub user: SystemAccount<'info>,
    #[account(
      mut,
    seeds = [b"whitelist", mint.key().as_ref(), user.key().as_ref()],
    bump = whitelist_entry.bump
  )]
    pub whitelist_entry: Account<'info, WhitelistEntry>,

    pub system_program: Program<'info, System>,
}

impl<'info> RemoveWhitelist<'info> {
    fn remove_whitelist(&mut self) -> Result<()> {
        self.whitelist_entry.is_whitelisted = false;

        Ok(())
    }
}

pub fn handler(ctx: Context<RemoveWhitelist>) -> Result<()> {
    ctx.accounts.remove_whitelist()
}
