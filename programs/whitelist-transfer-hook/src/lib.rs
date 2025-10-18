use anchor_lang::prelude::*;

declare_id!("C83eNwB5JkMLUYvkrqv3cczsbmd16Z55GcBSPBY493pL");

#[program]
pub mod whitelist_transfer_hook {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        msg!("Greetings from: {:?}", ctx.program_id);
        Ok(())
    }
}

#[derive(Accounts)]
pub struct Initialize {}
