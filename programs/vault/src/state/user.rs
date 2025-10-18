use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct User {
    pub address: Pubkey,
    pub amount: u64,
    pub bump: u8,
}
