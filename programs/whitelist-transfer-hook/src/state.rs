use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct WhiteListConfig {
    pub wallet: Pubkey,
    pub mint: Option<Pubkey>,
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct WhitelistEntry {
    pub wallet: Pubkey,
    pub bump: u8,
}
