use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct WhitelistEntry {
    pub address: Pubkey,
    pub is_whitelisted: bool,
    pub bump: u8,
}
