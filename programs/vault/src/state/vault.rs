use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct Vault {
    pub seed: u8,
    pub mint: Pubkey,
    pub bump: u8,
}
