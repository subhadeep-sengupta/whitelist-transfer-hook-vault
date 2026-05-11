use anchor_lang::prelude::*;

use crate::{error::VaultError, WhiteListConfig, WhitelistEntry};

#[derive(Accounts)]
#[instruction(user: Pubkey)]
pub struct AddToWhitelist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        seeds = [b"whitelist_entry", user.as_ref()],
        space = 8 + WhitelistEntry::INIT_SPACE,
        bump
    )]
    pub whitelist_entry: Account<'info, WhitelistEntry>,

    #[account(
        seeds = [b"whitelist_config", admin.key().as_ref()],
        bump = whitelist_config.bump,
        constraint = whitelist_config.wallet == admin.key() @ VaultError::Unauthorized
    )]
    pub whitelist_config: Account<'info, WhiteListConfig>,

    pub system_program: Program<'info, System>,
}

impl<'info> AddToWhitelist<'info> {
    pub fn add_to_whitelist(&mut self, bumps: AddToWhitelistBumps, user: Pubkey) -> Result<()> {
        self.whitelist_entry.set_inner(WhitelistEntry {
            wallet: user,
            bump: bumps.whitelist_entry,
        });

        Ok(())
    }
}
