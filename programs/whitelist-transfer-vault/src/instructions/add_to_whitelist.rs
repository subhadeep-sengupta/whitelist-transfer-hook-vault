use anchor_lang::prelude::*;

use crate::{VaultConfig, WhitelistEntry, VAULT_CONFIG_SEED, WHITELIST_SEED};

#[derive(Accounts)]
#[instruction(user: Pubkey)]
pub struct AddToWhitelist<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        seeds = [VAULT_CONFIG_SEED],
        bump = vault_pda.bump,
    )]
    pub vault_pda: Account<'info, VaultConfig>,
    #[account(
        init_if_needed,
        payer = admin,
        space = 8 + WhitelistEntry::INIT_SPACE,
        seeds = [WHITELIST_SEED, user.as_ref()],
        bump,
    )]
    pub whitelist_entry: Account<'info, WhitelistEntry>,

    pub system_program: Program<'info, System>,
}

impl<'info> AddToWhitelist<'info> {
    pub fn add_to_whitelist(&mut self, bumps: AddToWhitelistBumps, user: Pubkey) -> Result<()> {
        self.whitelist_entry.set_inner(WhitelistEntry {
            wallet: user,
            bump: bumps.whitelist_entry,
            balance: self.whitelist_entry.balance,
        });

        Ok(())
    }
}
