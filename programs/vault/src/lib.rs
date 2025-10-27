#![allow(unexpected_cfgs, deprecated, ambiguous_glob_reexports)]

use anchor_lang::prelude::*;

declare_id!("21KtwLdatXy7HXgyK8ohho4cKuTmjMtT4MogkNVAy4Ar");

mod constants;
mod errors;
mod instructions;
mod state;

use instructions::*;

#[program]
pub mod vault {
    use super::*;

    pub fn init_vault(ctx: Context<InitVault>, seed: u8) -> Result<()> {
        instructions::init_vault(ctx, seed)
    }

    pub fn close_vault(ctx: Context<CloseVault>) -> Result<()> {
        instructions::close_vault(ctx)
    }

    pub fn init_user(ctx: Context<InitUser>) -> Result<()> {
        instructions::init_user(ctx)
    }

    pub fn close_user(ctx: Context<CloseUser>) -> Result<()> {
        instructions::close_user(ctx)
    }

    pub fn init_mint(ctx: Context<InitMint>) -> Result<()> {
        instructions::init_mint(ctx)
    }

    pub fn deposit(ctx: Context<Deposit>, amount: u64) -> Result<()> {
        instructions::deposit(ctx, amount)
    }

    pub fn withdraw(ctx: Context<Withdraw>, amount: u64) -> Result<()> {
        instructions::withdraw(ctx, amount)
    }
}
