pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
pub use instructions::*;
pub use state::*;

use spl_discriminator::SplDiscriminate;

declare_id!("GKT2mM8YqWFiYSuNsyNPVzSfaZBRwGnosX3eUJt2UKQS");

pub const VAULT_PROGRAM_ID: Pubkey = pubkey!("4Vw9HhrxZ3nUV9WvmymJBm35kUcVpvffz71D6BgwEEZR");

pub const WHITELIST_SEED: &[u8] = b"whitelist-entry";

pub const VAULT_CONFIG_SEED: &[u8] = b"vault-config";

#[program]
pub mod transfer_hook {
    use super::*;

    pub fn initialize_extra_account_metas(
        ctx: Context<InitializeExtraAccountMetaList>,
    ) -> Result<()> {
        init_extra_meta_accounts::initialize_extra_account_meta_list(ctx)
    }

    #[instruction(
        discriminator = spl_transfer_hook_interface::instruction::ExecuteInstruction::SPL_DISCRIMINATOR_SLICE
    )]
    pub fn transfer_hook(ctx: Context<Execute>, amount: u64) -> Result<()> {
        execute::execute(ctx, amount)
    }
}
