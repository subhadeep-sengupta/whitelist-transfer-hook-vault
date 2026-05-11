use std::cell::RefMut;

use anchor_lang::prelude::*;
use anchor_spl::{
    token_2022::spl_token_2022::{
        extension::{
            transfer_hook::TransferHookAccount, BaseStateWithExtensionsMut,
            PodStateWithExtensionsMut,
        },
        pod::PodAccount,
    },
    token_interface::{Mint, TokenAccount},
};

use crate::{error::VaultError, WhiteListConfig, WhitelistEntry};

#[derive(Accounts)]
pub struct TransferHook<'info> {
    pub source_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,
    pub destination_token_account: InterfaceAccount<'info, TokenAccount>,
    /// CHECK: source token account owner must be user
    pub owner: UncheckedAccount<'info>,

    /// CHECK: Extra meta account list
    #[account(
        seeds = [b"extra-account-metas", mint.key().as_ref()],
        bump
    )]
    pub extra_meta_accounts: UncheckedAccount<'info>,

    #[account(
        seeds = [b"whitelist_config", whitelist_config.wallet.as_ref()],
        bump = whitelist_config.bump,
    )]
    pub whitelist_config: Account<'info, WhiteListConfig>,

    #[account(
        seeds = [b"whitelist_entry", owner.key().as_ref()],
        bump = whitelist_entry.bump
    )]
    pub whitelist_entry: Account<'info, WhitelistEntry>,
}

impl<'info> TransferHook<'info> {
    pub fn transfer_hook(&mut self, _amount: u64) -> Result<()> {
        self.check_is_transferring()?;

        require_keys_eq!(
            self.whitelist_config
                .mint
                .ok_or(VaultError::MintNotInitialized)?,
            self.mint.key()
        );
        require_keys_eq!(self.whitelist_entry.wallet, self.owner.key());

        msg!("Transfer allowed: owner is whitelisted");
        Ok(())
    }

    pub fn check_is_transferring(&mut self) -> Result<()> {
        let source_token_info = self.source_token_account.to_account_info();
        let mut account_data_ref: RefMut<&mut [u8]> = source_token_info.try_borrow_mut_data()?;

        let mut account = PodStateWithExtensionsMut::<PodAccount>::unpack(*account_data_ref)?;
        let account_extension = account.get_extension_mut::<TransferHookAccount>()?;

        require!(
            bool::from(account_extension.transferring),
            VaultError::NotTransferring
        );

        Ok(())
    }
}
