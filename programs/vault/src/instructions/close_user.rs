use anchor_lang::prelude::*;

use crate::{constants::USER_SEED, state::User};

#[derive(Accounts)]
pub struct CloseUser<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
      mut,
      close = user,
      seeds = [USER_SEED.as_bytes().as_ref(), user.key().as_ref()],
      bump = user_account.bump
    )]
    pub user_account: Account<'info, User>,

    pub system_program: Program<'info, System>,
}

impl<'info> CloseUser<'info> {
    fn close_user(&mut self) -> Result<()> {
        Ok(())
    }
}

pub fn close_user(ctx: Context<CloseUser>) -> Result<()> {
    ctx.accounts.close_user()
}
