use anchor_lang::prelude::*;

use crate::{constants::USER_SEED, state::User};

#[derive(Accounts)]
pub struct InitUser<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
      init,
      payer = user,
      space = User::DISCRIMINATOR.len() + User::INIT_SPACE,
      seeds = [USER_SEED.as_bytes().as_ref(), user.key().as_ref()],
      bump
    )]
    pub user_account: Account<'info, User>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitUser<'info> {
    fn init_user(&mut self, bumps: InitUserBumps) -> Result<()> {
        self.user_account.set_inner(User {
            address: self.user.key(),
            amount: 0,
            bump: bumps.user_account,
        });
        Ok(())
    }
}

pub fn init_user(ctx: Context<InitUser>) -> Result<()> {
    ctx.accounts.init_user(ctx.bumps)
}
