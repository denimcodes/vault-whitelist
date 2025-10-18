use anchor_lang::prelude::*;

declare_id!("BhFW4qCN9CTWTbBnq3mNvjfLbuXGfv8ex2Ha1M6VtfiG");

#[program]
pub mod vault {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
