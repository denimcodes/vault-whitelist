use anchor_lang::prelude::*;

#[error_code]
pub enum WhitelistError {
    #[msg("Sender not whitelisted")]
    SenderNotWhitelisted,
    #[msg("Recipient not whitelisted")]
    RecipientNotWhitelisted,
}
