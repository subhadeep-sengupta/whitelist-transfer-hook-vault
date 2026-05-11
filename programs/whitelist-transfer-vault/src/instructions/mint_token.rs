use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{
        mint_to, Mint, MintTo, TokenAccount, TokenInterface, ID as TOKEN_PROGRAM_ID,
    },
};

use crate::{error::VaultError, WhiteListConfig, WhitelistEntry};

#[derive(Accounts)]
pub struct MintToken<'info> {
    #[account(mut)]
    pub admin: Signer<'info>,

    #[account(
        mut,
        seeds = [b"whitelist_config", admin.key().as_ref()],
        bump = whitelist_config.bump,
        constraint = whitelist_config.wallet == admin.key() @ VaultError::Unauthorized
    )]
    pub whitelist_config: Account<'info, WhiteListConfig>,

    #[account(
        mut,
        address = whitelist_config.mint.ok_or(VaultError::MintNotInitialized)? @ VaultError::MintNotInitialized
    )]
    pub mint: InterfaceAccount<'info, Mint>,

    /// CHECK: the user receiving tokens, must be whitelisted
    pub recipient: UncheckedAccount<'info>,

    #[account(
        seeds = [b"whitelist_entry", recipient.key().as_ref()],
        bump = whitelist_entry.bump,
        constraint = whitelist_entry.wallet == recipient.key() @ VaultError::NotWhitelisted
    )]
    pub whitelist_entry: Account<'info, WhitelistEntry>,

    #[account(
        init_if_needed,
        payer = admin,
        associated_token::mint = mint,
        associated_token::authority = recipient,
        associated_token::token_program = token_program,
    )]
    pub recipient_ata: InterfaceAccount<'info, TokenAccount>,

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

impl<'info> MintToken<'info> {
    pub fn mint_token(&mut self, amount: u64) -> Result<()> {
        mint_to(
            CpiContext::new(
                TOKEN_PROGRAM_ID,
                MintTo {
                    mint: self.mint.to_account_info(),
                    to: self.recipient_ata.to_account_info(),
                    authority: self.admin.to_account_info(),
                },
            ),
            amount,
        )?;

        msg!("Minted {} tokens to {}", amount, self.recipient.key());
        Ok(())
    }
}
