use anchor_lang::prelude::*;

use crate::WhiteListConfig;

#[derive(Accounts)]
pub struct InitializeWhitelistConfig<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        space = 8 + WhiteListConfig::INIT_SPACE,
        seeds = [b"whitelist_config", admin.key().as_ref()],
        bump
    )]
    pub whitelist_config: Account<'info, WhiteListConfig>,

    pub system_program: Program<'info, System>,
}

impl<'info> InitializeWhitelistConfig<'info> {
    pub fn initialize_whitelist_config(
        &mut self,
        bumps: InitializeWhitelistConfigBumps,
    ) -> Result<()> {
        self.whitelist_config.set_inner(WhiteListConfig {
            wallet: self.admin.key(),
            mint: None,
            bump: bumps.whitelist_config,
        });
        Ok(())
    }
}
