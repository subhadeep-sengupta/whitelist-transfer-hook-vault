use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

use crate::{
    transfer_checked_with_hook, TokenTransferWithHookAccounts, VaultConfig, WhitelistEntry,
    TRANSFER_HOOK_PROGRAM_ID, VAULT_CONFIG_SEED, WHITELIST_SEED,
};

#[derive(Accounts)]
pub struct Withdraw<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_pda.bump,
    )]
    pub vault_pda: Account<'info, VaultConfig>,

    #[account(
        mut,
        token::mint = mint,
        token::authority = user,
        token::token_program = token_program
    )]
    pub user_token_account: InterfaceAccount<'info, TokenAccount>,
    #[account(mut)]
    pub vault_token_account: InterfaceAccount<'info, TokenAccount>,
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        seeds = [WHITELIST_SEED, user.key().as_ref()],
        bump = user_whitelist_entry.bump,
    )]
    pub user_whitelist_entry: Account<'info, WhitelistEntry>,

    #[account(
        seeds = [WHITELIST_SEED, vault_pda.key().as_ref()],
        bump = vault_whitelist_entry.bump,
    )]
    pub vault_whitelist_entry: Account<'info, WhitelistEntry>,

    /// CHECK: Checked by the transfer hook interface during token transfer.
    pub extra_account_meta_list: UncheckedAccount<'info>,

    #[account(address = crate::ID)]
    /// CHECK: The vault program id is needed by the transfer hook to derive whitelist PDAs.
    pub vault_program: UncheckedAccount<'info>,

    #[account(address = TRANSFER_HOOK_PROGRAM_ID)]
    /// CHECK: The current program is the configured transfer hook program.
    pub hook_program: UncheckedAccount<'info>,
    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> Withdraw<'info> {
    pub fn withdraw(&mut self, amount: u64) -> Result<()> {
        let signer_seeds: &[&[&[u8]]] = &[&[VAULT_CONFIG_SEED, &[self.vault_pda.bump]]];

        transfer_checked_with_hook(
            TokenTransferWithHookAccounts {
                source: self.vault_token_account.to_account_info(),
                mint: self.mint.to_account_info(),
                destination: self.user_token_account.to_account_info(),
                authority: self.vault_pda.to_account_info(),
                extra_meta_account_list: self.extra_account_meta_list.to_account_info(),
                vault_program: self.vault_program.to_account_info(),
                source_whitelist: self.vault_whitelist_entry.to_account_info(),
                destination_whitelist: self.user_whitelist_entry.to_account_info(),
                hook_program: self.hook_program.to_account_info(),
                token_program: self.token_program.to_account_info(),
                signer_seeds,
            },
            amount,
            self.mint.decimals,
        )?;

        self.user_whitelist_entry.balance = self
            .user_whitelist_entry
            .balance
            .checked_sub(amount)
            .unwrap();

        Ok(())
    }
}
