use anchor_lang::prelude::*;

use crate::{VaultConfig, WhitelistEntry, VAULT_CONFIG_SEED, WHITELIST_SEED};

#[derive(Accounts)]
#[instruction(user: Pubkey)]
pub struct RemoveFromWhitelist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_pda.bump,
    )]
    pub vault_pda: Account<'info, VaultConfig>,
    #[account(
        mut,
        close = admin,
        seeds = [WHITELIST_SEED, user.as_ref()],
        bump,
        constraint = whitelist_entry.wallet == user
    )]
    pub whitelist_entry: Account<'info, WhitelistEntry>,
}

impl<'info> RemoveFromWhitelist<'info> {
    pub fn remove_from_whitelist(&mut self, _user: Pubkey) -> Result<()> {
        Ok(())
    }
}
