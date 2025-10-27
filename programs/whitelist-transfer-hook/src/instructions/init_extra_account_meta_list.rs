use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;
use spl_tlv_account_resolution::{account::ExtraAccountMeta, seeds::Seed};

#[derive(Accounts)]
pub struct InitExtraAccountMetaList<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    pub mint: InterfaceAccount<'info, Mint>,
    #[account(
        mut,
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        bump
    )]
    pub extra_account_meta_list: AccountInfo<'info>,
}

impl<'info> InitExtraAccountMetaList<'info> {
    fn init_extra_account_meta_list(&mut self) -> Result<()> {
        let account_metas = [
            ExtraAccountMeta::new_with_seeds(
                &[
                    Seed::Literal {
                        bytes: b"whitelist".to_vec(),
                    },
                    Seed::AccountKey { index: 1 },
                    Seed::AccountKey { index: 5 },
                ],
                false,
                false,
            ),
            ExtraAccountMeta::new_with_seeds(
                &[
                    Seed::Literal {
                        bytes: b"whitelist".to_vec(),
                    },
                    Seed::AccountKey { index: 1 },
                    Seed::AccountKey { index: 6 },
                ],
                false,
                false,
            ),
        ];
        Ok(())
    }
}

pub fn handler(ctx: Context<InitExtraAccountMetaList>) -> Result<()> {
    ctx.accounts.init_extra_account_meta_list()
}
