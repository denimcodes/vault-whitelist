use anchor_lang::prelude::*;

#[error_code]
pub enum VaultError {
    #[msg("Not enough funds to withdraw")]
    InsufficientFunds,
}
