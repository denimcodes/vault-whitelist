use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};

#[derive(Accounts)]
pub struct InitMint<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,
    #[account(
    init,
    payer = admin,
    mint::authority = admin,
    mint::decimals = 6,
    mint::token_program = token_program,
    extensions::transfer_hook::authority = admin,
    extensions::transfer_hook::program_id = transfer_hook_program.key(),
  )]
    pub mint: InterfaceAccount<'info, Mint>,

    /// CHECK: Hook program id
    pub transfer_hook_program: UncheckedAccount<'info>,
    pub token_program: Interface<'info, TokenInterface>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitMint<'info> {
    fn init_mint(&mut self) -> Result<()> {
        Ok(())
    }
}

pub fn init_mint(ctx: Context<InitMint>) -> Result<()> {
    ctx.accounts.init_mint()
}
