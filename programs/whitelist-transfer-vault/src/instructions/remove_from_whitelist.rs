use anchor_lang::prelude::*;

use crate::{error::VaultError, WhiteListConfig, WhitelistEntry};

#[derive(Accounts)]
#[instruction(user: Pubkey)]
pub struct RemoveFromWhitelist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        close = admin,
        seeds = [b"whitelist_entry", user.as_ref()],
        bump = whitelist_entry.bump
    )]
    pub whitelist_entry: Account<'info, WhitelistEntry>,

    #[account(
        mut,
        seeds = [b"whitelist_config", admin.key().as_ref()],
        bump = whitelist_config.bump,
        constraint = whitelist_config.wallet == admin.key() @ VaultError::Unauthorized
    )]
    pub whitelist_config: Account<'info, WhiteListConfig>,

    pub system_program: Program<'info, System>,
}

impl<'info> RemoveFromWhitelist<'info> {
    pub fn remove_from_whitelist(&mut self, _user: Pubkey) -> Result<()> {
        Ok(())
    }
}
