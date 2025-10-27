use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;

use crate::state::WhitelistEntry;

#[derive(Accounts)]
pub struct CreateWhitelist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub user: SystemAccount<'info>,
    #[account(
    init_if_needed,
    payer = admin,
    space = WhitelistEntry::DISCRIMINATOR.len() + WhitelistEntry::INIT_SPACE,
    seeds = [b"whitelist", mint.key().as_ref(), user.key().as_ref()],
    bump
  )]
    pub whitelist_entry: Account<'info, WhitelistEntry>,

    pub system_program: Program<'info, System>,
}

impl<'info> CreateWhitelist<'info> {
    fn create_whitelist(&mut self, bumps: CreateWhitelistBumps) -> Result<()> {
        self.whitelist_entry.set_inner(WhitelistEntry {
            address: self.user.key(),
            is_whitelisted: true,
            bump: bumps.whitelist_entry,
        });

        Ok(())
    }
}

pub fn handler(ctx: Context<CreateWhitelist>) -> Result<()> {
    ctx.accounts.create_whitelist(ctx.bumps)
}
