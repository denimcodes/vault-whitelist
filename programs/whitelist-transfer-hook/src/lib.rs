#![allow(unexpected_cfgs, deprecated, ambiguous_glob_reexports)]

use anchor_lang::prelude::*;
use spl_discriminator::SplDiscriminate;
use spl_transfer_hook_interface::instruction::{
    ExecuteInstruction, InitializeExtraAccountMetaListInstruction,
};

mod errors;
mod instructions;
mod state;

use instructions::*;

declare_id!("9qe823Bfq9PoBeELeCWCjb3L3S7iHGxFJGxWUDatRb5F");

#[program]
pub mod whitelist_transfer_hook {
    use super::*;

    #[instruction(discriminator = InitializeExtraAccountMetaListInstruction::SPL_DISCRIMINATOR_SLICE)]
    pub fn initi_extra_account_meta_list(ctx: Context<InitExtraAccountMetaList>) -> Result<()> {
        instructions::init_extra_account_meta_list::handler(ctx)
    }

    #[instruction(discriminator = ExecuteInstruction::SPL_DISCRIMINATOR_SLICE)]
    pub fn transfer_hook(ctx: Context<TransferHook>) -> Result<()> {
        instructions::transfer_hook::handler(ctx)
    }
}
