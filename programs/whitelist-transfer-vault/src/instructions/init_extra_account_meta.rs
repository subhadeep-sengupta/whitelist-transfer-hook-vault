use anchor_lang::prelude::*;
use anchor_spl::token_interface::Mint;
use spl_tlv_account_resolution::{
    account::ExtraAccountMeta, seeds::Seed, state::ExtraAccountMetaList,
};

use crate::WhiteListConfig;

#[derive(Accounts)]
pub struct InitializeExtraAccountMetaList<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    pub mint: InterfaceAccount<'info, Mint>,

    /// CHECK: Extra Meta Accounts
    #[account(
        init,
        payer = admin,
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        bump,
        space = ExtraAccountMetaList::size_of(
            InitializeExtraAccountMetaList::extra_meta_accounts(Pubkey::default())?.len()
        ).unwrap()
    )]
    pub extra_meta_accounts: UncheckedAccount<'info>,
    #[account(
        seeds = [b"whitelist_config", admin.key().as_ref()],
        bump = whitelist_config.bump,
    )]
    pub whitelist_config: Account<'info, WhiteListConfig>,
    pub system_program: Program<'info, System>,
}

impl<'info> InitializeExtraAccountMetaList<'info> {
    pub fn extra_meta_accounts(whitelist_config: Pubkey) -> Result<Vec<ExtraAccountMeta>> {
        Ok(vec![
            ExtraAccountMeta::new_with_pubkey(&whitelist_config, false, false)?,
            ExtraAccountMeta::new_with_seeds(
                &[
                    Seed::Literal {
                        bytes: b"whitelist_entry".to_vec(),
                    },
                    Seed::AccountKey { index: 3 }, // owner at index 3
                ],
                false,
                false,
            )?,
        ])
    }
}
