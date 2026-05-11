use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenInterface};

use crate::{error::VaultError, WhiteListConfig};

#[derive(Accounts)]
pub struct InitializeMint<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        init,
        payer = admin,
        mint::decimals = 6,
        mint::authority = admin,
        extensions::transfer_hook::program_id = crate::ID,
        extensions::transfer_hook::authority = admin,
    )]
    pub mint: InterfaceAccount<'info, Mint>,

    #[account(
        mut,
        seeds = [b"whitelist_config", admin.key().as_ref()],
        bump = whitelist_config.bump,
        constraint = whitelist_config.wallet == admin.key() @ VaultError::Unauthorized
    )]
    pub whitelist_config: Account<'info, WhiteListConfig>,

    pub system_program: Program<'info, System>,

    pub token_program: Interface<'info, TokenInterface>,
}

impl<'info> InitializeMint<'info> {
    pub fn initialize_mint(&mut self) -> Result<()> {
        self.whitelist_config.mint = Some(self.mint.key());
        Ok(())
    }
}
